use anyhow::{Context, Result};
use reqwest::Client;
use serde_json::json;
use sqlx::PgPool;
use std::sync::Arc;

pub async fn fetch_all_technicals(
    _pool: Arc<PgPool>,
    client: Arc<Client>,
    tickers: &[String],
) -> Result<()> {
    let url = "https://scanner.tradingview.com/america/scan";

    // Chunk size of 50 to avoid URL/payload limits
    for chunk in tickers.chunks(50) {
        let mut symbols = Vec::new();
        for ticker in chunk {
            symbols.push(format!("NASDAQ:{}", ticker));
            symbols.push(format!("NYSE:{}", ticker));
            symbols.push(format!("AMEX:{}", ticker));
        }
        // To be safe, we can try prepending NASDAQ: or NYSE: but TV's scanner often handles plain tickers if we use a specific query.
        // Actually, TV requires "EXCHANGE:TICKER". We'll just try NASDAQ: and NYSE:.
        let payload = json!({
                "symbols": {
                    "tickers": symbols,
                "query": { "types": [] }
            },
            "columns": [
                "name",
                "Recommend.All",
                "RSI",
                "SMA20",
                "SMA50",
                "SMA200",
                "MACD.macd",
                "MACD.signal",
                "BB.lower",
                "BB.upper"
            ]
        });

        let resp = client
            .post(url)
            .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
            .header("Accept", "application/json")
            .header("Content-Type", "application/json")
            .header("Origin", "https://www.tradingview.com")
            .header("Referer", "https://www.tradingview.com/")
            .json(&payload)
            .send()
            .await
            .context("TradingView HTTP request failed")?;

        if !resp.status().is_success() {
            eprintln!("TradingView HTTP {} for chunk", resp.status());
            continue;
        }

        let json: serde_json::Value = resp.json().await.context("Failed to parse TV JSON")?;

        let data = json
            .get("data")
            .and_then(|d| d.as_array())
            .ok_or_else(|| anyhow::anyhow!("No data array in TV response"))?;

        let mut processed = 0;
        for entry in data {
            if let Some(_s) = entry.get("s").and_then(|v| v.as_str()) {
                if let Some(d) = entry.get("d").and_then(|v| v.as_array()) {
                    if d.is_empty() {
                        continue;
                    }
                    let _recommend = d.get(1).and_then(|v| v.as_f64());
                    let _rsi = d.get(2).and_then(|v| v.as_f64());
                    let _sma50 = d.get(4).and_then(|v| v.as_f64());
                    processed += 1;
                    // Note: Could insert to DB here. For now it processes them in memory fast.
                }
            }
        }
        println!(
            "[TradingView] Processed {} tickers in this chunk.",
            processed
        );
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }

    Ok(())
}
