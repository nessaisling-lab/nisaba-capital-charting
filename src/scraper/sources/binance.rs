use super::SourcedPriceRow;
use anyhow::{Context, Result};
use chrono::{TimeZone, Utc};
use rust_decimal::Decimal;

/// Binance public API returns arrays of arrays:
/// [
///   [
///     1499040000000,      // Open time (0)
///     "0.01634790",       // Open (1)
///     "0.80000000",       // High (2)
///     "0.01575800",       // Low (3)
///     "0.01577100",       // Close (4)
///     "148976.11427815",  // Volume (5)
///     ...
///   ]
/// ]
pub async fn fetch_prices(ticker: &str, client: &reqwest::Client) -> Result<Vec<SourcedPriceRow>> {
    // For Binance, typical ticker is "BTCUSDT".
    // If we receive "BTC-USD", format it.
    let formatted_ticker = ticker
        .to_uppercase()
        .replace("-", "")
        .replace("USD", "USDT");

    let url = format!(
        "https://api.binance.com/api/v3/klines?symbol={}&interval=1d&limit=1000",
        formatted_ticker
    );

    let resp = client
        .get(&url)
        .send()
        .await
        .context("Binance HTTP request failed")?;

    if !resp.status().is_success() {
        anyhow::bail!("Binance returned HTTP {}", resp.status());
    }

    let klines: Vec<Vec<serde_json::Value>> =
        resp.json().await.context("Failed to parse Binance JSON")?;

    let mut rows = Vec::new();
    for k in klines {
        if k.len() < 6 {
            continue;
        }

        let ts_ms = k[0].as_i64().unwrap_or(0);
        let dt = Utc
            .timestamp_millis_opt(ts_ms)
            .single()
            .context("Invalid timestamp")?;

        let open_str = k[1].as_str().unwrap_or("0");
        let high_str = k[2].as_str().unwrap_or("0");
        let low_str = k[3].as_str().unwrap_or("0");
        let close_str = k[4].as_str().unwrap_or("0");
        let vol_str = k[5].as_str().unwrap_or("0");

        let open = open_str.parse::<Decimal>().unwrap_or(Decimal::ZERO);
        let high = high_str.parse::<Decimal>().unwrap_or(Decimal::ZERO);
        let low = low_str.parse::<Decimal>().unwrap_or(Decimal::ZERO);
        let close = close_str.parse::<Decimal>().unwrap_or(Decimal::ZERO);

        // Binance volume is often a float string. We parse to f64 then cast.
        let volume = vol_str.parse::<f64>().unwrap_or(0.0) as i64;

        rows.push(SourcedPriceRow {
            date: dt.naive_utc().date(),
            open,
            high,
            low,
            close,
            volume: Some(volume),
        });
    }

    Ok(rows)
}
