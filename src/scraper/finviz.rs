use anyhow::Result;
use scraper::{Html, Selector};
use std::sync::Arc;

pub async fn fetch_and_store(
    pool: Arc<sqlx::PgPool>,
    client: Arc<reqwest::Client>,
    ticker: &str,
) -> Result<()> {
    let url = format!("https://finviz.com/quote.ashx?t={}", ticker);

    // We add some headers to ensure Finviz doesn't block us immediately
    let resp = client.get(&url)
        .header("Accept", "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,image/apng,*/*;q=0.8")
        .header("Accept-Language", "en-US,en;q=0.9")
        .header("Cache-Control", "no-cache")
        .send()
        .await?;

    let status = resp.status();
    let body = resp.text().await?;

    if !status.is_success() {
        eprintln!("[Finviz] Failed to fetch {}: {}", ticker, status);
        return Ok(());
    }

    let document = Html::parse_document(&body);
    // Finviz metrics are usually in a table with class "snapshot-table2"
    let table_selector = Selector::parse("table.snapshot-table2").unwrap();
    let cell_selector = Selector::parse("td").unwrap();

    let mut target_price: Option<f64> = None;
    let mut short_float: Option<f64> = None;
    let mut insider_own: Option<f64> = None;
    let mut rsi_14: Option<f64> = None;

    if let Some(table) = document.select(&table_selector).next() {
        let cells: Vec<_> = table.select(&cell_selector).collect();
        // The cells are alternating Label, Value, Label, Value
        for i in (0..cells.len()).step_by(2) {
            if i + 1 >= cells.len() {
                break;
            }
            let label = cells[i].text().collect::<String>().trim().to_string();
            let value = cells[i + 1].text().collect::<String>().trim().to_string();

            match label.as_str() {
                "Target Price" => target_price = parse_f64(&value),
                "Short Float" => short_float = parse_percent(&value),
                "Insider Own" => insider_own = parse_percent(&value),
                "RSI (14)" => rsi_14 = parse_f64(&value),
                _ => {}
            }
        }
    } else {
        eprintln!("[Finviz] Could not find snapshot-table2 for {}", ticker);
        // Might be blocked by captcha or anti-bot.
    }

    // Insert into DB
    sqlx::query(
        r#"
        INSERT INTO finviz_data (ticker, target_price, short_float, insider_own, rsi_14, updated_at)
        VALUES ($1, $2, $3, $4, $5, NOW())
        ON CONFLICT (ticker) DO UPDATE SET
            target_price = EXCLUDED.target_price,
            short_float = EXCLUDED.short_float,
            insider_own = EXCLUDED.insider_own,
            rsi_14 = EXCLUDED.rsi_14,
            updated_at = NOW()
        "#,
    )
    .bind(ticker)
    .bind(target_price)
    .bind(short_float)
    .bind(insider_own)
    .bind(rsi_14)
    .execute(&*pool)
    .await?;

    Ok(())
}

fn parse_f64(s: &str) -> Option<f64> {
    if s == "-" {
        return None;
    }
    s.replace(',', "").parse().ok()
}

fn parse_percent(s: &str) -> Option<f64> {
    if s == "-" {
        return None;
    }
    s.trim_end_matches('%')
        .replace(',', "")
        .parse::<f64>()
        .ok()
        .map(|v| v / 100.0)
}
