use anyhow::{Context, Result};
use chrono::NaiveDate;
use nisaba_engine::models::AlphaVantageResponse;
use rust_decimal::Decimal;
use std::sync::Arc;

pub async fn fetch_all_tickers(
    pool: Arc<sqlx::PgPool>,
    client: Arc<reqwest::Client>,
    api_key: Arc<String>,
    limiter: Arc<governor::DefaultDirectRateLimiter>,
) {
    for ticker in crate::watchlist() {
        limiter.until_ready().await;
        match fetch_and_store(ticker, &pool, &client, &api_key).await {
            Ok(inserted) => {
                println!("[{ticker}] Inserted {inserted} new price rows");
                crate::log_fetch(
                    &pool,
                    "alpha_vantage",
                    Some(ticker),
                    "price_data",
                    "ok",
                    None,
                )
                .await;
            }
            Err(e) => {
                eprintln!("[{ticker}] Price error (skipping): {e:#}");
                crate::log_fetch(
                    &pool,
                    "alpha_vantage",
                    Some(ticker),
                    "price_data",
                    "error",
                    Some(&e.to_string()),
                )
                .await;
            }
        }
    }
}

/// Fetch price data for astro-priority tickers (top/bottom ranked by astro score).
/// Called before `fetch_all_tickers` so the most astrologically interesting tickers
/// get financial data first, before API budget is exhausted.
pub async fn fetch_priority_prices(
    pool: Arc<sqlx::PgPool>,
    client: Arc<reqwest::Client>,
    api_key: Arc<String>,
    limiter: Arc<governor::DefaultDirectRateLimiter>,
    priority_tickers: &[String],
) {
    let watchlist_set: std::collections::HashSet<&str> =
        crate::watchlist().iter().copied().collect();

    for ticker in priority_tickers {
        // Skip tickers already in the watchlist (they'll be fetched by fetch_all_tickers)
        if watchlist_set.contains(ticker.as_str()) {
            continue;
        }
        limiter.until_ready().await;
        match fetch_and_store(ticker, &pool, &client, &api_key).await {
            Ok(inserted) => {
                println!("[{ticker}] (astro priority) Inserted {inserted} new price rows");
                crate::log_fetch(
                    &pool,
                    "alpha_vantage",
                    Some(ticker),
                    "price_data",
                    "ok",
                    None,
                )
                .await;
            }
            Err(e) => {
                eprintln!("[{ticker}] (astro priority) Price error: {e:#}");
                crate::log_fetch(
                    &pool,
                    "alpha_vantage",
                    Some(ticker),
                    "price_data",
                    "error",
                    Some(&e.to_string()),
                )
                .await;
            }
        }
    }
}

pub(crate) async fn fetch_and_store(
    ticker: &str,
    pool: &sqlx::PgPool,
    client: &reqwest::Client,
    api_key: &str,
) -> Result<u64> {
    // Wave 6.A1 — try Alpha Vantage first, fall through to Yahoo + Stooq.
    match fetch_av(ticker, client, api_key).await {
        Ok(rows) => {
            let n = insert_av_rows(ticker, pool, rows).await?;
            return Ok(n);
        }
        Err(e) => {
            eprintln!("[Prices] {ticker}: AV failed ({e}). Falling back to Yahoo/Stooq...");
        }
    }

    let (rows, source) = crate::sources::fetch_fallback_chain(ticker, client).await?;
    eprintln!(
        "[Prices] {ticker}: filled from {source} ({} rows)",
        rows.len()
    );
    insert_sourced_rows(ticker, pool, &rows, source).await
}

/// Alpha Vantage primary fetch — returns parsed time series or error on rate limit.
async fn fetch_av(
    ticker: &str,
    client: &reqwest::Client,
    api_key: &str,
) -> Result<AlphaVantageResponse> {
    let url = format!(
        "https://www.alphavantage.co/query\
         ?function=TIME_SERIES_DAILY\
         &symbol={ticker}\
         &apikey={api_key}\
         &outputsize=compact"
    );

    let mut body: serde_json::Value = serde_json::Value::Null;
    for attempt in 0..2 {
        let response = client
            .get(&url)
            .send()
            .await
            .context("HTTP request to Alpha Vantage failed")?;
        if !response.status().is_success() {
            anyhow::bail!("Alpha Vantage returned HTTP {}", response.status());
        }
        body = response
            .json()
            .await
            .context("Failed to parse Alpha Vantage response")?;

        if body.get("Note").is_some() || body.get("Information").is_some() {
            let msg = body
                .get("Note")
                .or_else(|| body.get("Information"))
                .cloned()
                .unwrap_or_else(|| serde_json::Value::String("unknown error".to_string()));
            anyhow::bail!("AV rate limit: {msg}");
        }
        break;
    }

    serde_json::from_value(body).context("Failed to parse time series")
}

async fn insert_av_rows(
    ticker: &str,
    pool: &sqlx::PgPool,
    parsed: AlphaVantageResponse,
) -> Result<u64> {
    let mut inserted = 0u64;
    for (date_str, entry) in &parsed.time_series {
        let date = NaiveDate::parse_from_str(date_str, "%Y-%m-%d")
            .context(format!("Invalid date: {date_str}"))?;
        let open: Decimal = entry.open.parse().context("parse open")?;
        let high: Decimal = entry.high.parse().context("parse high")?;
        let low: Decimal = entry.low.parse().context("parse low")?;
        let close: Decimal = entry.close.parse().context("parse close")?;
        let volume: i64 = entry.volume.parse().context("parse volume")?;

        let result = sqlx::query(
            "INSERT INTO price_data (ticker, date, open, high, low, close, volume, data_source) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, 'alpha_vantage') \
             ON CONFLICT (ticker, date) DO UPDATE SET \
             open = EXCLUDED.open, \
             high = EXCLUDED.high, \
             low = EXCLUDED.low, \
             close = EXCLUDED.close, \
             volume = EXCLUDED.volume, \
             data_source = EXCLUDED.data_source",
        )
        .bind(ticker)
        .bind(date)
        .bind(open)
        .bind(high)
        .bind(low)
        .bind(close)
        .bind(volume)
        .execute(pool)
        .await
        .context("DB insert failed (AV)")?;
        inserted += result.rows_affected();
    }
    Ok(inserted)
}

/// Wave 6.A1 — insert rows from a fallback source (Yahoo/Stooq) with provenance tag.
async fn insert_sourced_rows(
    ticker: &str,
    pool: &sqlx::PgPool,
    rows: &[crate::sources::SourcedPriceRow],
    source: &str,
) -> Result<u64> {
    let mut inserted = 0u64;
    for r in rows {
        let result = sqlx::query(
            "INSERT INTO price_data (ticker, date, open, high, low, close, volume, data_source) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
             ON CONFLICT (ticker, date) DO UPDATE SET \
             open = EXCLUDED.open, \
             high = EXCLUDED.high, \
             low = EXCLUDED.low, \
             close = EXCLUDED.close, \
             volume = EXCLUDED.volume, \
             data_source = EXCLUDED.data_source",
        )
        .bind(ticker)
        .bind(r.date)
        .bind(r.open)
        .bind(r.high)
        .bind(r.low)
        .bind(r.close)
        .bind(r.volume.unwrap_or(0))
        .bind(source)
        .execute(pool)
        .await
        .context("DB insert failed (fallback)")?;
        inserted += result.rows_affected();
    }
    Ok(inserted)
}

/// Bulk price fetch for the entire 5000+ ticker universe.
/// Skips Alpha Vantage (to avoid rate limits) and goes directly to Yahoo/Stooq.
pub async fn fetch_universe_prices(
    pool: Arc<sqlx::PgPool>,
    client: Arc<reqwest::Client>,
    all_tickers: &[String],
) {
    let semaphore = Arc::new(tokio::sync::Semaphore::new(20));
    let mut tasks = Vec::new();

    for ticker in all_tickers {
        let ticker = ticker.clone();
        let pool = Arc::clone(&pool);
        let client = Arc::clone(&client);
        let permit = Arc::clone(&semaphore).acquire_owned().await.unwrap();

        tasks.push(tokio::spawn(async move {
            let _permit = permit;

            tokio::time::sleep(std::time::Duration::from_millis(300)).await;

            match crate::sources::fetch_fallback_chain(&ticker, &client).await {
                Ok((rows, source)) => {
                    match insert_sourced_rows(&ticker, pool.as_ref(), &rows, source).await {
                        Ok(inserted) => {
                            if inserted > 0 {
                                println!("[Bulk Prices] {ticker}: +{inserted} rows from {source}");
                            }
                        }
                        Err(e) => eprintln!("[Bulk Prices] DB error for {ticker}: {e}"),
                    }
                }
                Err(e) => {
                    eprintln!("[Bulk Prices] {ticker}: fallback fetch failed: {e}");
                }
            }
        }));
    }

    let total = tasks.len();
    for (i, task) in tasks.into_iter().enumerate() {
        let _ = task.await;
        if (i + 1) % 500 == 0 {
            println!("[Bulk Prices] Progress: {}/{}", i + 1, total);
        }
    }
}
