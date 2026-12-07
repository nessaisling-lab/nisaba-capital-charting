use super::SourcedPriceRow;
use anyhow::{Context, Result};

use rust_decimal::Decimal;
use serde::Deserialize;
use std::env;

#[derive(Deserialize, Debug)]
struct AlpacaResponse {
    bars: Option<Vec<AlpacaBar>>,
}

#[derive(Deserialize, Debug)]
struct AlpacaBar {
    t: String,
    o: f64,
    h: f64,
    l: f64,
    c: f64,
    v: i64,
}

pub async fn fetch_prices(ticker: &str, client: &reqwest::Client) -> Result<Vec<SourcedPriceRow>> {
    let api_key = env::var("APCA_API_KEY_ID").unwrap_or_default();
    let secret_key = env::var("APCA_API_SECRET_KEY").unwrap_or_default();

    if api_key.is_empty() || secret_key.is_empty() {
        anyhow::bail!(
            "Alpaca keys not found in environment (APCA_API_KEY_ID, APCA_API_SECRET_KEY)"
        );
    }

    let url = format!(
        "https://data.alpaca.markets/v2/stocks/{}/bars?timeframe=1Day&limit=1000",
        ticker.to_uppercase()
    );

    let resp = client
        .get(&url)
        .header("APCA-API-KEY-ID", api_key)
        .header("APCA-API-SECRET-KEY", secret_key)
        .send()
        .await
        .context("HTTP request to Alpaca failed")?;

    if !resp.status().is_success() {
        anyhow::bail!("Alpaca returned HTTP {}", resp.status());
    }

    let body: AlpacaResponse = resp.json().await.context("Failed to parse Alpaca JSON")?;

    let mut rows = Vec::new();
    if let Some(bars) = body.bars {
        for bar in bars {
            let dt = chrono::DateTime::parse_from_rfc3339(&bar.t)
                .context(format!("Failed to parse date: {}", bar.t))?;

            let open = Decimal::from_f64_retain(bar.o).unwrap_or(Decimal::ZERO);
            let high = Decimal::from_f64_retain(bar.h).unwrap_or(Decimal::ZERO);
            let low = Decimal::from_f64_retain(bar.l).unwrap_or(Decimal::ZERO);
            let close = Decimal::from_f64_retain(bar.c).unwrap_or(Decimal::ZERO);

            rows.push(SourcedPriceRow {
                date: dt.naive_utc().date(),
                open,
                high,
                low,
                close,
                volume: Some(bar.v),
            });
        }
    }

    Ok(rows)
}
