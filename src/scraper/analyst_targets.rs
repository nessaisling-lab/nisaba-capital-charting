//! Analyst price targets via Finnhub /stock/price-target (Wave 6.A3).
//!
//! Per-ticker fetch returns low/median/high targets aggregated across
//! analysts plus the analyst count. Stored once per ticker (latest
//! fetch wins) — Finnhub updates these maybe weekly, no need to keep
//! a daily history.
//!
//! Free tier: 60 calls/min shared with other Finnhub modules. Budget
//! 30 tickers per run leaves headroom for news + recommendations.

use anyhow::{Context, Result};
use rust_decimal::prelude::FromPrimitive;
use rust_decimal::Decimal;

use std::sync::Arc;

const MAX_PER_RUN: usize = 5500;

// We don't need a specific struct layout, we'll parse JSON dynamically.

pub async fn fetch_analyst_targets(pool: Arc<sqlx::PgPool>, client: Arc<reqwest::Client>) {
    let stale: Vec<String> = sqlx::query_scalar(
        "SELECT cm.ticker FROM company_metadata cm \
         WHERE NOT EXISTS ( \
             SELECT 1 FROM analyst_targets at \
             WHERE at.ticker = cm.ticker \
               AND at.last_updated > NOW() - INTERVAL '7 days' \
         ) \
         ORDER BY cm.ticker \
         LIMIT $1",
    )
    .bind(MAX_PER_RUN as i32)
    .fetch_all(pool.as_ref())
    .await
    .unwrap_or_default();

    if stale.is_empty() {
        println!("[Analyst Targets] All tickers fresh (within 7 days). Skipping.");
        return;
    }

    println!(
        "[Analyst Targets] Fetching {} stale ticker(s)...",
        stale.len()
    );
    for ticker in &stale {
        match fetch_one(ticker, &client).await {
            Ok(Some((low, median, high, num))) => {
                let _ = upsert(&pool, ticker, low, median, high, num).await;
                crate::log_fetch(&pool, "finnhub", Some(ticker), "price-target", "ok", None).await;
            }
            Ok(None) => {
                println!("[Analyst Targets] {ticker}: no analyst coverage");
            }
            Err(e) => {
                let msg = e.to_string();
                eprintln!("[Analyst Targets] {ticker}: {e}");
                crate::log_fetch(
                    &pool,
                    "finnhub",
                    Some(ticker),
                    "price-target",
                    "error",
                    Some(&msg),
                )
                .await;
            }
        }
        // Minimal sleep as we use browser headers to avoid blocks
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }
    println!("[Analyst Targets] Done.");
}

async fn fetch_one(
    ticker: &str,
    _client: &reqwest::Client,
) -> Result<Option<(Option<f64>, Option<f64>, Option<f64>, Option<i32>)>> {
    let session = crate::sources::yahoo::YahooSession::global().await?;
    let crumb = session.get_crumb().await?;

    let url = format!(
        "https://query2.finance.yahoo.com/v10/finance/quoteSummary/{}?modules=financialData&crumb={}",
        ticker, crumb
    );

    let resp = session
        .client
        .get(&url)
        .header(
            "User-Agent",
            "Mozilla/5.0 (compatible; PursuitDashboard/11.4)",
        )
        .header("Accept", "application/json")
        .send()
        .await
        .context("Yahoo quoteSummary request failed")?;

    if !resp.status().is_success() {
        anyhow::bail!("Yahoo quoteSummary HTTP {}", resp.status());
    }

    let body: serde_json::Value = resp
        .json()
        .await
        .context("Yahoo quoteSummary JSON parse failed")?;

    if let Some(results) = body
        .pointer("/quoteSummary/result")
        .and_then(|v| v.as_array())
    {
        if let Some(result) = results.first() {
            if let Some(financial_data) = result.get("financialData") {
                let get_val = |key: &str| -> Option<f64> {
                    financial_data
                        .get(key)
                        .and_then(|v| v.get("raw"))
                        .and_then(|v| v.as_f64())
                };

                let low = get_val("targetLowPrice").filter(|&v| v > 0.0);
                let median = get_val("targetMedianPrice").filter(|&v| v > 0.0);
                let high = get_val("targetHighPrice").filter(|&v| v > 0.0);
                let num = get_val("numberOfAnalystOpinions")
                    .map(|v| v as i32)
                    .filter(|&v| v > 0);

                if low.is_none() && median.is_none() && high.is_none() {
                    return Ok(None);
                }
                return Ok(Some((low, median, high, num)));
            }
        }
    }

    Ok(None)
}

async fn upsert(
    pool: &sqlx::PgPool,
    ticker: &str,
    low: Option<f64>,
    median: Option<f64>,
    high: Option<f64>,
    num_analysts: Option<i32>,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO analyst_targets \
         (ticker, fetch_date, low_target, median_target, high_target, n_analysts, last_updated) \
         VALUES ($1, CURRENT_DATE, $2, $3, $4, $5, NOW()) \
         ON CONFLICT (ticker) DO UPDATE SET \
             fetch_date    = EXCLUDED.fetch_date, \
             low_target    = EXCLUDED.low_target, \
             median_target = EXCLUDED.median_target, \
             high_target   = EXCLUDED.high_target, \
             n_analysts    = EXCLUDED.n_analysts, \
             last_updated  = NOW()",
    )
    .bind(ticker)
    .bind(low.and_then(Decimal::from_f64))
    .bind(median.and_then(Decimal::from_f64))
    .bind(high.and_then(Decimal::from_f64))
    .bind(num_analysts)
    .execute(pool)
    .await
    .context("Failed to upsert analyst_targets")?;
    Ok(())
}

/// Single-ticker variant for FetchThisTicker flow.
pub async fn fetch_one_and_store(
    pool: Arc<sqlx::PgPool>,
    client: Arc<reqwest::Client>,
    ticker: &str,
) -> Result<()> {
    if let Some((low, median, high, num)) = fetch_one(ticker, &client).await? {
        upsert(&pool, ticker, low, median, high, num).await?;
        println!("[{ticker}] Analyst targets stored");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::Client;

    #[tokio::test]
    async fn test_fetch_one_yahoo() {
        let client = Client::new();
        // AAPL should definitely have analyst targets
        let res = fetch_one("AAPL", &client).await.unwrap();
        assert!(res.is_some());
        let (low, median, high, num) = res.unwrap();
        println!(
            "AAPL targets: low={:?}, med={:?}, high={:?}, num={:?}",
            low, median, high, num
        );
        assert!(low.is_some());
        assert!(high.is_some());
        assert!(num.unwrap_or(0) > 0);
    }
}
