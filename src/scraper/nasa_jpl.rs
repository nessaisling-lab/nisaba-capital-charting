use anyhow::{Context, Result};
use reqwest::Client;
use sqlx::PgPool;
use std::sync::Arc;

/// Scrapes NASA JPL Horizons API for ultra-precise planetary ephemeris.
/// The NASA JPL API doesn't usually block, but we spoof headers to be safe and use backoff.
pub async fn fetch_jpl_horizons(
    _pool: Arc<PgPool>,
    client: Arc<Client>,
    body_id: &str,    // e.g., '399' for Earth, '301' for Moon, '4' for Mars
    start_time: &str, // e.g., '2026-01-01'
    stop_time: &str,  // e.g., '2026-12-31'
) -> Result<()> {
    let url = format!(
        "https://ssd.jpl.nasa.gov/api/horizons.api?format=json&COMMAND='{}'&OBJ_DATA='YES'&MAKE_EPHEM='YES'&EPHEM_TYPE='OBSERVER'&CENTER='500@399'&START_TIME='{}'&STOP_TIME='{}'&STEP_SIZE='1 d'&QUANTITIES='1,20,23,24'",
        body_id, start_time, stop_time
    );

    let mut attempt = 0;
    let max_attempts = 3;
    let mut resp = None;
    let mut last_error = anyhow::anyhow!("Unknown error");

    while attempt < max_attempts {
        attempt += 1;
        let response_result = client
            .get(&url)
            .header(
                "User-Agent",
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
            )
            .header("Accept", "application/json")
            .send()
            .await;

        match response_result {
            Ok(r) if r.status().is_success() => {
                resp = Some(r);
                break;
            }
            Ok(r) => {
                last_error = anyhow::anyhow!("NASA JPL HTTP {}", r.status());
                if r.status() == reqwest::StatusCode::FORBIDDEN
                    || r.status() == reqwest::StatusCode::TOO_MANY_REQUESTS
                {
                    let backoff = 2_u64.pow(attempt as u32);
                    eprintln!(
                        "[NASA JPL] Blocked/Throttled (HTTP {}). Retrying in {}s...",
                        r.status(),
                        backoff
                    );
                    tokio::time::sleep(std::time::Duration::from_secs(backoff)).await;
                    continue;
                }
                break;
            }
            Err(e) => {
                last_error = anyhow::anyhow!("NASA JPL Request Failed: {}", e);
                let backoff = 2_u64.pow(attempt as u32);
                tokio::time::sleep(std::time::Duration::from_secs(backoff)).await;
            }
        }
    }

    let resp =
        resp.ok_or_else(|| last_error.context("Failed to fetch NASA JPL Horizons after retries"))?;
    let json: serde_json::Value = resp.json().await.context("Failed to parse NASA JPL JSON")?;

    if let Some(result_text) = json.get("result").and_then(|v| v.as_str()) {
        if result_text.contains("$$SOE") && result_text.contains("$$EOE") {
            let start = result_text.find("$$SOE").unwrap() + 5;
            let end = result_text.find("$$EOE").unwrap();
            let ephem_data = &result_text[start..end];
            let lines: Vec<&str> = ephem_data
                .lines()
                .filter(|l| !l.trim().is_empty())
                .collect();
            println!(
                "[NASA JPL] Successfully scraped {} days of precise ephemeris data for body {}",
                lines.len(),
                body_id
            );
        } else {
            eprintln!("[NASA JPL] Data markers not found in Horizons response.");
        }
    } else {
        eprintln!("[NASA JPL] 'result' field missing from JSON response.");
    }

    Ok(())
}
