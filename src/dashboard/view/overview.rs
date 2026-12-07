use iced::widget::canvas::Canvas;
use iced::widget::{checkbox, column, container, row, rule, text, Column, Row, Space};
use iced::{Alignment, Element, Length};

use super::shared::gutter_scroll;
use crate::charts::{AstroMarker, LagrangeSparkline, PriceChart};
use crate::font;
use crate::helpers;
use crate::indicators::{compute_lagrange_score, compute_ticker_score, Indicators};
use crate::patterns;
use crate::signals::generate_signal_bullets;
use crate::state::{Dashboard, Message};
use crate::theme;

use super::shared::{explain, make_gauge, editorial_heading, section_rule};

impl Dashboard {
    pub(crate) fn view_overview(&self) -> Element<'_, Message> {
        // ── Chart data ──────────────────────────────────────
        let rows_chrono: Vec<_> = self.rows.iter().rev().cloned().collect();
        let max_bars = self.chart_timeframe.max_bars();
        let visible_rows: Vec<_> = if rows_chrono.len() > max_bars {
            rows_chrono[rows_chrono.len() - max_bars..].to_vec()
        } else {
            rows_chrono.clone()
        };

        let chart_data: Vec<f32> = visible_rows
            .iter()
            .map(|r| r.close.to_string().parse::<f32>().unwrap_or(0.0))
            .collect();
        let volumes: Vec<i64> = visible_rows.iter().map(|r| r.volume).collect();

        let (sma20, sma50, bb_upper, bb_lower) = match &self.indicators {
            Some(ind) => {
                let trim = |v: &[Option<f32>]| -> Vec<Option<f32>> {
                    if v.len() > max_bars {
                        v[v.len() - max_bars..].to_vec()
                    } else {
                        v.to_vec()
                    }
                };
                (
                    trim(&ind.sma20),
                    trim(&ind.sma50),
                    trim(&ind.bb_upper),
                    trim(&ind.bb_lower),
                )
            }
            None => (vec![], vec![], vec![], vec![]),
        };

        let mut astro_markers: Vec<AstroMarker> = if self.show_chart_lagrange {
            self.lagrange_history
                .iter()
                .filter_map(|lh| {
                    let idx = visible_rows.iter().position(|r| r.date == lh.score_date)?;
                    let astro = lh.astro_score.unwrap_or(50.0);
                    if astro >= 75.0 {
                        Some(AstroMarker {
                            bar_index: idx,
                            label: "★".to_string(),
                            favorable: true,
                        })
                    } else if astro <= 25.0 {
                        Some(AstroMarker {
                            bar_index: idx,
                            label: "⚠".to_string(),
                            favorable: false,
                        })
                    } else {
                        None
                    }
                })
                .collect()
        } else {
            vec![]
        };

        // Retrograde station markers (Rx = red, Direct = green)
        let planet_glyph = |p: &str| match p {
            "Mercury" => "☿",
            "Venus" => "♀",
            "Mars" => "♂",
            "Jupiter" => "♃",
            "Saturn" => "♄",
            _ => "?",
        };
        if self.show_retrogrades {
            for ev in &self.retrograde_events {
                if let Some(idx) = visible_rows.iter().position(|r| r.date == ev.fetch_date) {
                    let is_direct = ev.station == "D";
                    astro_markers.push(AstroMarker {
                        bar_index: idx,
                        label: format!("{}{}", planet_glyph(&ev.planet), ev.station),
                        favorable: is_direct,
                    });
                }
            }
        }

        let chart: Element<Message> = if self.rows.is_empty() {
            container(
                column![
                    text(format!("{} — Awaiting Data", self.selected_ticker))
                        .font(font::DISPLAY)
                        .size(theme::text_lg()),
                    text(format!(
                        "No price history loaded for {} yet.",
                        self.selected_ticker
                    ))
                    .size(theme::text_base()),
                    text("Run the scraper to fetch OHLCV data, then refresh.")
                        .size(theme::text_sm()),
                ]
                .spacing(6)
                .align_x(Alignment::Center),
            )
            .center_x(Length::Fill)
            .padding([40, 20])
            .into()
        } else {
            // v12.0.B — precompute OHLC f32s + price range once per
            // construction so the hover redraw path becomes O(1) field
            // reads instead of O(n) Decimal→String→f32 parses.
            let ohlc_f32 = crate::charts::PriceChart::precompute_ohlc(&visible_rows);
            let (price_min, price_max) = crate::charts::PriceChart::compute_price_range(
                &chart_data,
                &ohlc_f32,
                &bb_upper,
                &bb_lower,
            );
            Canvas::new(PriceChart {
                data: chart_data.clone(),
                ticker: self.selected_ticker.clone(),
                sma20,
                sma50,
                bb_upper,
                bb_lower,
                rows_chrono: visible_rows.clone(),
                volumes,
                astro_markers,
                draw_progress: self.chart_draw_progress,
                tooltip_dims: self.tooltip_size.dims(),
                cache: std::sync::Arc::clone(&self.price_chart_cache),
                price_min,
                price_max,
                ohlc_f32,
            })
            .width(Length::Fill)
            .height(Length::Fixed(300.0))
            .into()
        };

        // Sparkline — v11.5.C5 explanation tooltip
        let sparkline_strip = column![
            explain(
                text("Lagrange Score — 90-day history").size(theme::text_base()),
                "90-day rolling Lagrange composite. Spot regime shifts: rising line = Astro+Financial signals converging bullish; falling = bearish concordance.",
            ),
            Canvas::new(LagrangeSparkline {
                history: self.lagrange_history.clone()
            })
            .width(Length::Fill)
            .height(Length::Fixed(60.0)),
        ]
        .spacing(2);

        // Indicators
        let indicator_row: Element<Message> = match &self.indicators {
            None => row![text(if self.rows.is_empty() {
                "Indicators: —"
            } else {
                "Indicators: loading..."
            })
            .size(theme::text_base())]
            .spacing(20)
            .into(),
            Some(ind) => {
                let rsi_val = Indicators::last(&ind.rsi_vals);
                let sma20_val = Indicators::last(&ind.sma20);
                let sma50_val = Indicators::last(&ind.sma50);
                let macd_val = Indicators::last(&ind.macd_line);
                let sig_val = Indicators::last(&ind.macd_sig);

                let rsi_str = rsi_val
                    .map(|v| format!("RSI(14): {v:.1}"))
                    .unwrap_or_else(|| "RSI: —".into());
                let macd_str = match (macd_val, sig_val) {
                    (Some(m), Some(s)) => format!("MACD: {m:+.2}  Signal: {s:+.2}"),
                    _ => "MACD: —".into(),
                };
                let sma_str = match (sma20_val, sma50_val) {
                    (Some(a), Some(b)) => format!(
                        "SMA20: {}  SMA50: {}",
                        helpers::format_price(a as f64),
                        helpers::format_price(b as f64),
                    ),
                    _ => "SMA: —".into(),
                };
                let analyst_str = match &self.analyst_rating {
                    Some(r) => {
                        let total = r.strong_buy + r.buy + r.hold + r.sell + r.strong_sell;
                        if total == 0 {
                            "Analysts: —".into()
                        } else {
                            format!(
                                "Analysts: {}SB {}B {}H {}S {}SS",
                                r.strong_buy, r.buy, r.hold, r.sell, r.strong_sell
                            )
                        }
                    }
                    None => "Analysts: —".into(),
                };
                let sentiment_str = match &self.sentiment {
                    Some(s) => {
                        let label = s.sentiment_label.as_deref().unwrap_or("—");
                        let score = s
                            .sentiment_score
                            .as_ref()
                            .map(|v| format!(" ({v:.2})"))
                            .unwrap_or_default();
                        format!("Sentiment: {label}{score}")
                    }
                    None => "Sentiment: —".into(),
                };
                let short_str = match &self.short_interest {
                    Some(si) => si
                        .short_pct
                        .as_ref()
                        .map(|p| format!("Short%: {p:.1}%"))
                        .unwrap_or_else(|| "Short%: —".into()),
                    None => "Short%: —".into(),
                };

                column![
                    row![
                        text(rsi_str).font(font::INTER).size(theme::text_base()),
                        text(macd_str).font(font::INTER).size(theme::text_base()),
                        text(sma_str).font(font::INTER).size(theme::text_base()),
                    ]
                    .spacing(theme::SPACE_LG),
                    row![
                        text(analyst_str).font(font::INTER).size(theme::text_base()),
                        text(sentiment_str)
                            .font(font::INTER)
                            .size(theme::text_base()),
                        text(short_str).font(font::INTER).size(theme::text_base()),
                    ]
                    .spacing(theme::SPACE_LG),
                ]
                .spacing(theme::SPACE_XS)
                .into()
            }
        };

        // Timeframe selector
        let timeframe_bar: Row<Message> = crate::state::ChartTimeframe::all().iter().fold(
            row![text("Timeframe:").size(theme::text_sm())]
                .spacing(4)
                .align_y(Alignment::Center),
            |r, &tf| {
                let label = if tf == self.chart_timeframe {
                    format!("[{}]", tf.label())
                } else {
                    tf.label().to_string()
                };
                r.push(
                    iced::widget::button(text(label).size(theme::text_sm()))
                        .on_press(Message::SetTimeframe(tf)),
                )
            },
        );

        // Patterns
        let chart_data_chrono: Vec<f32> = self
            .rows
            .iter()
            .rev()
            .map(|r| r.close.to_string().parse::<f32>().unwrap_or(0.0))
            .collect();
        let patterns_section: Element<'_, Message> = if let Some(ref ind) = self.indicators {
            let detected = patterns::detect_patterns(&chart_data_chrono, ind);
            if detected.is_empty() {
                text("Patterns: none detected")
                    .size(theme::text_sm())
                    .into()
            } else {
                let items: Vec<Element<Message>> = detected
                    .iter()
                    .map(|p| {
                        let color = if p.is_bullish() {
                            theme::ZONE_OPTIMAL
                        } else {
                            theme::ZONE_MISALIGNED
                        };
                        let icon = if p.is_bullish() { "▲" } else { "▼" };
                        text(format!("  {icon} {}", p.label()))
                            .size(theme::text_sm())
                            .color(color)
                            .into()
                    })
                    .collect();
                column![
                    text("Technical Patterns").size(theme::text_base()),
                    Column::with_children(items).spacing(2),
                ]
                .spacing(3)
                .into()
            }
        } else {
            text("Patterns: —").size(theme::text_sm()).into()
        };

        // ── Gauges ──────────────────────────────────────────
        // Apply gauge sweep animation to crypto sentiment
        let animated_fg = self.fear_greed.as_ref().map(|(score, label)| {
            let anim_score = if self.gauge_anim_progress < 1.0 {
                crate::animation::lerp(
                    self.gauge_anim_from,
                    self.gauge_anim_to,
                    crate::animation::ease_out_cubic(self.gauge_anim_progress),
                )
            } else {
                *score
            };
            (anim_score, label.clone())
        });
        // v11.6.H — gauge titles disambiguated. Lagrange is THE primary
        // composite — its title gets a bold ★ prefix so users see it as
        // "the score" while the others are tagged as supporting market /
        // pure-astro / pure-technical context.
        let crypto_gauge = make_gauge(
            "Market: Crypto F&G".to_string(),
            animated_fg,
            match &self.fear_greed_err {
                Some(_) => "unavailable".to_string(),
                None => "loading...".to_string(),
            },
        );
        let equities_gauge = make_gauge(
            "Market: Equities F&G".to_string(),
            self.market_fg.clone(),
            match &self.market_fg_err {
                Some(e) => format!("err: {}", &e[..e.len().min(60)]),
                None => "loading...".to_string(),
            },
        );
        let ticker_gauge = match &self.indicators {
            Some(ind) => {
                let (score, label) = compute_ticker_score(ind, &self.rows, &self.sentiment);
                make_gauge(
                    format!("Technical: {}", self.selected_ticker),
                    Some((score, label)),
                    String::new(),
                )
            }
            None => make_gauge(
                format!("Technical: {}", self.selected_ticker),
                None,
                if self.rows.is_empty() {
                    "no data".to_string()
                } else {
                    "loading...".to_string()
                },
            ),
        };
        let astro_gauge = make_gauge(
            format!("Astrology: {}", self.selected_ticker),
            self.astro_score.as_ref().and_then(|s| {
                let score = s.astro_score? as f32;
                let label = s.astro_label.clone().unwrap_or_default();
                Some((score, label))
            }),
            "run scraper".to_string(),
        );
        let lagrange_gauge = match &self.indicators {
            Some(ind) => {
                let (score, label, _) = compute_lagrange_score(
                    ind,
                    &self.rows,
                    &self.sentiment,
                    &self.astro_score,
                    &self.macro_data,
                    &self.short_interest,
                    &self.rss_tone,
                );
                make_gauge(
                    format!("\u{2605} LAGRANGE: {}", self.selected_ticker),
                    Some((score, label)),
                    String::new(),
                )
            }
            None => make_gauge(
                format!("\u{2605} LAGRANGE: {}", self.selected_ticker),
                None,
                if self.rows.is_empty() {
                    "no data".to_string()
                } else {
                    "loading...".to_string()
                },
            ),
        };

        // v11.5.B4 — all 5 gauges side-by-side in a single row
        // v11.5.C3 — each gauge wrapped with explain() for hover tooltip
        let gauges_row = row![
            explain(
                crypto_gauge,
                "Crypto / Risk Sentiment — Alternative.me Fear & Greed (0=extreme fear, 100=extreme greed). Crypto is the canary for risk-on / risk-off appetite.",
            ),
            explain(
                equities_gauge,
                "Equities Sentiment — derived from VIX, advance-decline, put/call ratio, NYSE highs/lows. Mirrors the broader US stock market mood.",
            ),
            explain(
                ticker_gauge,
                "Ticker Score — short-term technical signal: RSI, momentum, volume, sentiment news flow. Independent of the astrology engine.",
            ),
            explain(
                astro_gauge,
                "Astrology Score — natal-chart geometry + current transits + aspect patterns + fixed stars + Arabic Parts. The pure-astro signal before financial blending.",
            ),
            explain(
                lagrange_gauge,
                "★ THE PRIMARY SCORE. Lagrange is the adaptive composite of all 5 inputs (Astro × Financial × Macro × Short × Sentiment). Weights shift based on signal agreement (concordance). When other gauges disagree with Lagrange, trust Lagrange — it's already weighted them.",
            ),
        ]
        .spacing(12);

        // ── Signal Intelligence ─────────────────────────────
        let signal_section = if self.rows.is_empty() {
            column![
                text("Signal Intelligence")
                    .font(font::DISPLAY)
                    .size(theme::text_lg()),
                text(format!(
                    "No price data for {} yet — run the scraper to fetch OHLCV history.",
                    self.selected_ticker
                ))
                .size(theme::text_base()),
            ]
            .spacing(4)
        } else {
            match &self.indicators {
                None => column![
                    text("Signal Intelligence")
                        .font(font::DISPLAY)
                        .size(theme::text_lg()),
                    text("Loading indicators...").size(theme::text_base()),
                ]
                .spacing(4),
                Some(ind) => {
                    let (lagrange, lagrange_label, _) = compute_lagrange_score(
                        ind,
                        &self.rows,
                        &self.sentiment,
                        &self.astro_score,
                        &self.macro_data,
                        &self.short_interest,
                        &self.rss_tone,
                    );
                    let bullets = generate_signal_bullets(
                        &self.selected_ticker,
                        ind,
                        &self.rows,
                        &self.sentiment,
                        &self.astro_score,
                        &self.macro_data,
                        &self.short_interest,
                        &self.analyst_rating,
                        &self.earnings,
                        &self.rss_tone,
                    );
                    let bullet_items: Vec<Element<Message>> = bullets
                        .iter()
                        .map(|b| text(format!("  • {b}")).size(theme::text_base()).into())
                        .collect();
                    let verdict = text(format!(
                        "  Lagrange Score: {lagrange:.0}/100 — {lagrange_label}"
                    ))
                    .font(font::INTER)
                    .size(theme::text_base());
                    column![
                        text(format!("Signal Intelligence: {}", self.selected_ticker))
                            .font(font::DISPLAY)
                            .size(theme::text_lg()),
                        rule::horizontal(1),
                        Column::with_children(bullet_items).spacing(4),
                        rule::horizontal(1),
                        verdict,
                    ]
                    .spacing(6)
                }
            }
        };

        // ── Scored Universe / Ranking ───────────────────────
        let watchlist_section = if self.watchlist.is_empty() {
            column![
                text("Scored Universe")
                    .font(font::DISPLAY)
                    .size(theme::text_lg()),
                text("Loading...").size(theme::text_base()),
            ]
            .spacing(4)
        } else {
            let sort_label = if self.sort_watchlist_by_score {
                "Sort: Score ▼"
            } else {
                "Sort: Ticker A–Z"
            };
            let panel_header = row![
                text(format!(
                    "Scored Universe  —  {} tickers",
                    self.watchlist.len()
                ))
                .font(font::DISPLAY)
                .size(theme::text_lg())
                .width(Length::Fill),
                iced::widget::button(text(sort_label).size(theme::text_base()))
                    .on_press(Message::ToggleWatchlistSort),
            ]
            .spacing(8)
            .align_y(Alignment::Center);

            let hdr = row![
                text("#")
                    .size(theme::text_base())
                    .width(Length::Fixed(24.0)),
                text("Ticker")
                    .size(theme::text_base())
                    .width(Length::Fixed(64.0)),
                text("Score")
                    .size(theme::text_base())
                    .width(Length::Fixed(90.0)),
                text("Astro")
                    .size(theme::text_base())
                    .width(Length::Fixed(100.0)),
                text("Sentiment")
                    .size(theme::text_base())
                    .width(Length::Fixed(120.0)),
                text("Short%").size(theme::text_base()).width(Length::Fill),
            ]
            .spacing(8);

            let rank_rows: Vec<Element<Message>> = self
                .watchlist
                .iter()
                .enumerate()
                .map(|(i, w)| {
                    let score = w.quick_score();
                    let astro_str = match (w.astro_score, w.astro_label.as_deref()) {
                        (Some(s), Some(l)) => format!("{s:.0} {l}"),
                        (Some(s), None) => format!("{s:.0}"),
                        _ => "—".into(),
                    };
                    let sent_str = match (w.sentiment_score.as_ref(), w.sentiment_label.as_deref())
                    {
                        (Some(s), Some(l)) => format!("{l} ({s:.2})"),
                        (Some(s), None) => s.to_string(),
                        _ => "—".into(),
                    };
                    let short_str = w
                        .short_pct
                        .as_ref()
                        .map(|p| format!("{p:.1}%"))
                        .unwrap_or_else(|| "—".into());
                    let (zone_color, score_zone) = match score as u32 {
                        0..=24 => (theme::ZONE_MISALIGNED, "Mis"),
                        25..=44 => (theme::ZONE_UNFAVORABLE, "Unf"),
                        45..=55 => (theme::ZONE_NEUTRAL, "Neu"),
                        56..=75 => (theme::ZONE_FAVORABLE, "Fav"),
                        _ => (theme::ZONE_OPTIMAL, "Opt"),
                    };
                    let ticker_btn =
                        iced::widget::button(text(w.ticker.clone()).size(theme::text_base()))
                            .on_press(Message::TickerSelected(w.ticker.clone()));
                    row![
                        text(format!("{}", i + 1))
                            .font(font::INTER)
                            .size(theme::text_base())
                            .width(Length::Fixed(24.0)),
                        ticker_btn,
                        text(format!("{score:.0} {score_zone}"))
                            .font(font::INTER)
                            .size(theme::text_base())
                            .color(zone_color)
                            .width(Length::Fixed(90.0)),
                        text(astro_str)
                            .font(font::INTER)
                            .size(theme::text_base())
                            .width(Length::Fixed(100.0)),
                        text(sent_str)
                            .font(font::INTER)
                            .size(theme::text_base())
                            .width(Length::Fixed(120.0)),
                        text(short_str)
                            .font(font::INTER)
                            .size(theme::text_base())
                            .width(Length::Fill),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .into()
                })
                .collect();

            column![
                panel_header,
                rule::horizontal(1),
                hdr,
                rule::horizontal(1),
                gutter_scroll(Column::with_children(rank_rows).spacing(4), 240.0),
            ]
            .spacing(5)
        };

        // ── Polymarket ──────────────────────────────────────
        let polymarket_section: Element<'_, Message> = if self.polymarket.is_empty() {
            column![
                text("Prediction Markets (Polymarket)")
                    .font(font::DISPLAY)
                    .size(theme::text_md()),
                text("No prediction market data yet. Run the scraper to fetch top markets.")
                    .size(theme::text_sm()),
            ]
            .spacing(4)
            .into()
        } else {
            let pm_items: Vec<Element<Message>> = self
                .polymarket
                .iter()
                .take(8)
                .map(|m| {
                    let yes_pct = m
                        .outcome_yes
                        .as_ref()
                        .map(|d| {
                            format!(
                                "{:.0}%",
                                d.to_string().parse::<f64>().unwrap_or(0.0) * 100.0
                            )
                        })
                        .unwrap_or_else(|| "—".into());
                    let vol = m
                        .volume
                        .as_ref()
                        .map(|d| {
                            let v = d.to_string().parse::<f64>().unwrap_or(0.0);
                            if v >= 999_500.0 {
                                format!("${:.1}M", v / 1_000_000.0)
                            } else if v >= 1_000.0 {
                                format!("${:.0}K", v / 1_000.0)
                            } else {
                                format!("${v:.0}")
                            }
                        })
                        .unwrap_or_else(|| "—".into());
                    let cat = m.category.as_deref().unwrap_or("—");
                    row![
                        text(yes_pct)
                            .font(font::INTER)
                            .size(theme::text_base())
                            .width(Length::Fixed(48.0)),
                        text(cat.to_string())
                            .size(theme::text_xs())
                            .width(Length::Fixed(70.0)),
                        text(m.question.clone())
                            .font(font::BODY)
                            .size(theme::text_sm())
                            .width(Length::Fill),
                        text(vol)
                            .font(font::INTER)
                            .size(theme::text_xs())
                            .width(Length::Fixed(70.0)),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center)
                    .into()
                })
                .collect();
            column![
                text("Prediction Markets (Polymarket)")
                    .font(font::DISPLAY)
                    .size(theme::text_md()),
                gutter_scroll(Column::with_children(pm_items).spacing(3), 140.0),
            ]
            .spacing(4)
            .into()
        };

        // ── Editorial Layout (Nisaba Light Theme) ─────────
        let macro_strip = self.build_macro_strip();

        // 1. Price Action Section
        let chart_controls = row![
            checkbox(self.show_retrogrades)
                .label("Astrological Retrogrades (☿ Rx)")
                .on_toggle(|_| Message::ToggleChartRetrogrades)
                .size(16)
                .text_size(theme::text_sm())
                .spacing(5),
            checkbox(self.show_chart_lagrange)
                .label("Lagrange Extremes (★/⚠)")
                .on_toggle(|_| Message::ToggleChartLagrange)
                .size(16)
                .text_size(theme::text_sm())
                .spacing(5),
        ]
        .spacing(20);

        let price_section = column![
            editorial_heading("Price Action"),
            row![timeframe_bar, Space::new().width(Length::Fill), chart_controls].align_y(Alignment::Center),
            Space::new().height(Length::Fixed(theme::SPACE_SM)),
            chart,
        ];

        // 2. Sentiment & Scores Section
        let sentiment_section = column![
            editorial_heading("Sentiment & Scores"),
            Space::new().height(Length::Fixed(theme::SPACE_SM)),
            gauges_row,
            Space::new().height(Length::Fixed(theme::SPACE_MD)),
            sparkline_strip,
        ];

        // 3. Middle Row: Technicals & Signals
        let middle_row = row![
            column![
                editorial_heading("Technical Indicators"),
                Space::new().height(Length::Fixed(theme::SPACE_SM)),
                indicator_row,
                Space::new().height(Length::Fixed(theme::SPACE_MD)),
                editorial_heading("Patterns"),
                Space::new().height(Length::Fixed(theme::SPACE_SM)),
                patterns_section,
            ]
            .width(Length::FillPortion(2)),
            column![
                signal_section
            ].width(Length::FillPortion(3)),
        ]
        .spacing(theme::SPACE_XL);

        // 4. Bottom Row: Macro, Watchlist, Polymarket
        let bottom_row = row![
            column![
                editorial_heading("Macro"),
                Space::new().height(Length::Fixed(theme::SPACE_SM)),
                macro_strip,
                Space::new().height(Length::Fixed(theme::SPACE_LG)),
                polymarket_section,
            ]
            .width(Length::FillPortion(3)),
            column![
                watchlist_section
            ].width(Length::FillPortion(2)),
        ]
        .spacing(theme::SPACE_XL);

        column![
            price_section,
            section_rule(),
            sentiment_section,
            section_rule(),
            middle_row,
            section_rule(),
            bottom_row
        ]
        .spacing(theme::SPACE_LG)
        .into()
    }
}
