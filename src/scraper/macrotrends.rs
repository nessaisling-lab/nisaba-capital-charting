use anyhow::{Context, Result};
use reqwest::Client;
use std::sync::Arc;

use sqlx::PgPool;

pub async fn fetch_macrotrends_data(
    _pool: Arc<PgPool>,
    client: Arc<Client>,
    ticker: &str,
) -> Result<()> {
    // Macrotrends URL structure is slightly tricky as it requires the company name, but often redirects
    // if we just provide the ticker. e.g., https://www.macrotrends.net/stocks/charts/AAPL/apple/pe-ratio
    let url = format!(
        "https://www.macrotrends.net/stocks/charts/{}/-/pe-ratio",
        ticker
    );

    let mut attempt = 0;
    let max_attempts = 3;
    let mut resp = None;
    let mut last_error = anyhow::anyhow!("Unknown error");

    while attempt < max_attempts {
        attempt += 1;
        // Spoofing typical browser headers to bypass basic Cloudflare/bot protections
        let response_result = client
            .get(&url)
            .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
            .header("Accept", "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,image/apng,*/*;q=0.8,application/signed-exchange;v=b3;q=0.7")
            .header("Accept-Language", "en-US,en;q=0.9")
            .header("Sec-Ch-Ua", "\"Not_A Brand\";v=\"8\", \"Chromium\";v=\"120\", \"Google Chrome\";v=\"120\"")
            .header("Sec-Ch-Ua-Mobile", "?0")
            .header("Sec-Ch-Ua-Platform", "\"Windows\"")
            .header("Sec-Fetch-Dest", "document")
            .header("Sec-Fetch-Mode", "navigate")
            .header("Sec-Fetch-Site", "none")
            .header("Sec-Fetch-User", "?1")
            .header("Upgrade-Insecure-Requests", "1")
            .send()
            .await;

        match response_result {
            Ok(r) if r.status().is_success() => {
                resp = Some(r);
                break;
            }
            Ok(r) => {
                last_error = anyhow::anyhow!("Macrotrends HTTP {}", r.status());
                if r.status() == reqwest::StatusCode::FORBIDDEN
                    || r.status() == reqwest::StatusCode::TOO_MANY_REQUESTS
                {
                    let backoff = 2_u64.pow(attempt as u32);
                    eprintln!(
                        "[Macrotrends] Blocked (HTTP {}). Retrying in {}s...",
                        r.status(),
                        backoff
                    );
                    tokio::time::sleep(std::time::Duration::from_secs(backoff)).await;
                    continue;
                }
                break;
            }
            Err(e) => {
                last_error = anyhow::anyhow!("Macrotrends Request Failed: {}", e);
                let backoff = 2_u64.pow(attempt as u32);
                tokio::time::sleep(std::time::Duration::from_secs(backoff)).await;
            }
        }
    }

    let resp =
        resp.ok_or_else(|| last_error.context("Failed to fetch Macrotrends after retries"))?;
    let html = resp
        .text()
        .await
        .context("Failed to read Macrotrends HTML")?;

    // We look for: var originalData = [{...}];
    if let Some(start_idx) = html.find("var originalData = ") {
        let after_start = &html[start_idx + "var originalData = ".len()..];
        if let Some(end_idx) = after_start.find("];") {
            let json_str = &after_start[..end_idx + 1];
            // Attempt to parse it
            if let Ok(data) = serde_json::from_str::<serde_json::Value>(json_str) {
                if let Some(arr) = data.as_array() {
                    println!(
                        "[Macrotrends] Successfully extracted {} historical data points for {}",
                        arr.len(),
                        ticker
                    );
                    // Extracting the most recent value for preview
                    if let Some(latest) = arr.last() {
                        println!("[Macrotrends] Latest data point: {:?}", latest);
                    }
                }
            } else {
                eprintln!("[Macrotrends] Failed to parse JSON data block");
            }
        }
    } else {
        eprintln!("[Macrotrends] Could not locate data block in HTML. They may have changed structure or blocked us.");
    }

    Ok(())
}
