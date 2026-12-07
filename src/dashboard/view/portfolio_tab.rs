use iced::widget::{button, column, row, text, text_input, Column, Row, Space};
use iced::{Alignment, Element, Length};

use super::shared::{card, editorial_heading, editorial_subheading, section_rule, explain};
use crate::font;
use crate::helpers;
use crate::state::{Dashboard, Message};
use crate::theme;

impl Dashboard {
    pub(crate) fn view_portfolio(&self) -> Element<'_, Message> {
        // ── Portfolio P&L Section ────────────────────────────
        let portfolio_section = self.build_portfolio_section();

        // ── Named Watchlists Manager ─────────────────────────
        let wl_dropdown: Row<Message> =
            self.named_watchlists
                .iter()
                .fold(row![].spacing(4), |r, wl| {
                    let is_active = self.active_watchlist_id == Some(wl.id);
                    let label = if is_active {
                        format!("▶ {}", wl.name)
                    } else {
                        wl.name.clone()
                    };
                    r.push(
                        button(text(label).size(theme::text_sm()))
                            .on_press(Message::SelectNamedWatchlist(wl.id)),
                    )
                });

        let wl_create_row = row![
            text_input("New watchlist name…", &self.new_watchlist_name)
                .on_input(Message::NewWatchlistNameInput)
                .on_submit(Message::CreateWatchlist)
                .width(Length::Fixed(200.0))
                .size(theme::text_sm()),
            button(text("+").size(theme::text_sm())).on_press(Message::CreateWatchlist),
        ]
        .spacing(6);

        let wl_tickers_section = if self.watchlist_tickers_list.is_empty() {
            column![text("No tickers in this watchlist.").size(theme::text_sm())].spacing(4)
        } else {
            let ticker_chips: Vec<Element<Message>> = self
                .watchlist_tickers_list
                .iter()
                .map(|t| {
                    row![
                        text(t).size(theme::text_base()),
                        button(
                            text(crate::icons::X_LG.to_string())
                                .font(crate::icons::PHOSPHOR)
                                .size(theme::text_sm())
                        )
                        .on_press(Message::WatchlistRemoveTicker(t.clone())),
                    ]
                    .spacing(4)
                    .into()
                })
                .collect();
            Column::with_children(ticker_chips).spacing(2)
        };

        let wl_add_row = row![
            text_input("Add ticker…", &self.watchlist_add_ticker)
                .on_input(Message::WatchlistAddTickerInput)
                .on_submit(Message::WatchlistAddTicker)
                .width(Length::Fixed(120.0))
                .size(theme::text_sm()),
            button(text("Add").size(theme::text_sm())).on_press(Message::WatchlistAddTicker),
        ]
        .spacing(6);

        let wl_actions = row![
            button(text("Delete Watchlist").size(theme::text_sm()))
                .on_press(Message::DeleteActiveWatchlist),
            button(text("Export CSV").size(theme::text_sm())).on_press(Message::ExportCsv),
            button(text("Import to Portfolio").size(theme::text_sm()))
                .on_press(Message::ImportWatchlistToPortfolio),
        ]
        .spacing(8);

        let watchlist_mgr = column![
            wl_dropdown,
            wl_create_row,
            Space::new().height(Length::Fixed(8.0)),
            wl_tickers_section,
            wl_add_row,
            Space::new().height(Length::Fixed(8.0)),
            wl_actions,
        ]
        .spacing(6);

        // ── Transaction Log ───────────────────────────────
        let tx_section: Element<'_, Message> = {
            let action_label = &self.tx_action;
            let input_row = row![
                button(text(action_label).size(theme::text_sm())).on_press(Message::TxToggleAction),
                text_input("Ticker", &self.tx_ticker_input)
                    .on_input(Message::TxTickerInput)
                    .width(Length::FillPortion(2))
                    .size(theme::text_sm()),
                text_input("Shares", &self.tx_shares_input)
                    .on_input(Message::TxSharesInput)
                    .width(Length::FillPortion(2))
                    .size(theme::text_sm()),
                text_input("Price", &self.tx_price_input)
                    .on_input(Message::TxPriceInput)
                    .on_submit(Message::TxSubmit)
                    .width(Length::FillPortion(2))
                    .size(theme::text_sm()),
                button(text("Add").size(theme::text_sm())).on_press(Message::TxSubmit),
            ]
            .spacing(6)
            .align_y(Alignment::Center);

            let tx_rows: Vec<Element<Message>> = self
                .transactions
                .iter()
                .take(20)
                .map(|tx| {
                    let color = if tx.action == "BUY" {
                        theme::ZONE_OPTIMAL
                    } else {
                        theme::ZONE_MISALIGNED
                    };
                    let total = tx.shares * tx.price;
                    row![
                        text(&tx.action)
                            .size(theme::text_sm())
                            .color(color)
                            .width(Length::FillPortion(2)),
                        text(&tx.ticker)
                            .size(theme::text_sm())
                            .width(Length::FillPortion(3)),
                        text(format!("{:.1}", tx.shares))
                            .size(theme::text_sm())
                            .width(Length::FillPortion(3)),
                        text(helpers::format_price(tx.price as f64))
                            .size(theme::text_sm())
                            .width(Length::FillPortion(3)),
                        text(format!("${}", helpers::format_compact(total as f64)))
                            .size(theme::text_sm())
                            .width(Length::FillPortion(3)),
                        text(tx.trade_date.to_string())
                            .size(theme::text_sm())
                            .width(Length::FillPortion(4)),
                        button(text("✕").size(theme::text_sm())).on_press(Message::TxDelete(tx.id)),
                    ]
                    .spacing(4)
                    .into()
                })
                .collect();

            column![
                input_row,
                Space::new().height(Length::Fixed(8.0)),
                Column::with_children(tx_rows).spacing(1),
            ]
            .spacing(6)
            .into()
        };

        let macro_strip = self.build_macro_strip();

        // ── Portfolio Metrics ────────────────────────────────
        let metrics_card = card(row![
            column![
                explain(text("Sharpe Ratio").size(theme::text_sm()), "Risk-adjusted return vs Risk-Free Rate"),
                text(format!("{:.2}", self.portfolio_metrics.sharpe_ratio))
                    .font(font::DISPLAY)
                    .size(theme::text_2xl())
                    .color(if self.portfolio_metrics.sharpe_ratio > 1.0 { theme::ZONE_OPTIMAL } else { theme::ZONE_NEUTRAL }),
            ].width(Length::FillPortion(1)),
            column![
                explain(text("Max Drawdown").size(theme::text_sm()), "Largest peak-to-trough drop"),
                text(format!("{:.1}%", self.portfolio_metrics.max_drawdown))
                    .font(font::DISPLAY)
                    .size(theme::text_2xl())
                    .color(theme::ZONE_MISALIGNED),
            ].width(Length::FillPortion(1)),
            column![
                explain(text("Beta").size(theme::text_sm()), "Volatility relative to SPY"),
                text(format!("{:.2}", self.portfolio_metrics.beta))
                    .font(font::DISPLAY)
                    .size(theme::text_2xl())
                    .color(if self.portfolio_metrics.beta < 1.0 { theme::ZONE_OPTIMAL } else { theme::ZONE_NEUTRAL }),
            ].width(Length::FillPortion(1)),
        ].spacing(20));

        let top_section = column![
            editorial_heading("Portfolio & Macro"),
            Space::new().height(Length::Fixed(theme::SPACE_MD)),
            metrics_card,
            Space::new().height(Length::Fixed(theme::SPACE_MD)),
            card(macro_strip)
        ];
        
        let portfolio_section_full = column![
            editorial_subheading("Active Positions"),
            Space::new().height(Length::Fixed(theme::SPACE_SM)),
            card(portfolio_section)
        ];

        let bottom_section = row![
            column![
                editorial_subheading("Transactions"),
                Space::new().height(Length::Fixed(theme::SPACE_SM)),
                card(tx_section)
            ].width(Length::FillPortion(2)),
            column![
                editorial_subheading("Watchlists"),
                Space::new().height(Length::Fixed(theme::SPACE_SM)),
                card(watchlist_mgr)
            ].width(Length::FillPortion(1)),
        ]
        .spacing(theme::SPACE_XL);

        column![
            top_section,
            section_rule(),
            portfolio_section_full,
            section_rule(),
            bottom_section
        ]
        .spacing(theme::SPACE_LG)
        .into()
    }

    /// Build the portfolio P&L section (used by Portfolio tab).
    fn build_portfolio_section(&self) -> Column<'_, Message> {
        if !self.portfolio_pnl.is_empty() {
            let hdr = row![
                text("Ticker").size(theme::text_sm()).width(Length::FillPortion(2)),
                text("Shares").size(theme::text_sm()).width(Length::FillPortion(2)),
                text("Avg Cost").size(theme::text_sm()).width(Length::FillPortion(2)),
                text("Last").size(theme::text_sm()).width(Length::FillPortion(2)),
                text("P&L").size(theme::text_sm()).width(Length::FillPortion(3)),
                text("P&L %").size(theme::text_sm()).width(Length::FillPortion(2)),
                text("Astro").size(theme::text_sm()).width(Length::FillPortion(3)),
            ]
            .spacing(6);

            let mut total_cost = 0.0_f64;
            let mut total_value = 0.0_f64;

            let pos_rows: Vec<Element<Message>> = self
                .portfolio_pnl
                .iter()
                .map(|p| {
                    let cost_basis = p.shares as f64 * p.avg_cost as f64;
                    let last_price = p
                        .last_close
                        .as_ref()
                        .and_then(|v| v.to_string().parse::<f64>().ok())
                        .unwrap_or(0.0);
                    let mkt_value = p.shares as f64 * last_price;
                    let pnl = mkt_value - cost_basis;
                    let pnl_pct = if cost_basis > 0.0 {
                        pnl / cost_basis * 100.0
                    } else {
                        0.0
                    };

                    total_cost += cost_basis;
                    total_value += mkt_value;

                    let pnl_color = if pnl > 0.0 {
                        theme::ZONE_OPTIMAL
                    } else if pnl < 0.0 {
                        theme::ZONE_MISALIGNED
                    } else {
                        theme::ZONE_NEUTRAL
                    };
                    let astro_label = match (&p.astro_score, &p.astro_label) {
                        (Some(s), Some(l)) => format!("{s:.0} {l}"),
                        _ => "---".to_string(),
                    };

                    row![
                        text(&p.ticker).size(theme::text_sm()).width(Length::FillPortion(2)),
                        text(format!("{:.1}", p.shares)).size(theme::text_sm()).width(Length::FillPortion(2)),
                        text(helpers::format_price(p.avg_cost as f64)).size(theme::text_sm()).width(Length::FillPortion(2)),
                        text(if last_price > 0.0 { helpers::format_price(last_price) } else { "---".to_string() }).size(theme::text_sm()).width(Length::FillPortion(2)),
                        text(format!("{:+.0}", pnl)).size(theme::text_sm()).color(pnl_color).width(Length::FillPortion(3)),
                        text(helpers::format_pct(pnl_pct)).size(theme::text_sm()).color(pnl_color).width(Length::FillPortion(2)),
                        text(astro_label).size(theme::text_sm()).width(Length::FillPortion(3)),
                    ]
                    .spacing(6)
                    .into()
                })
                .collect();

            let total_pnl = total_value - total_cost;
            let total_pnl_pct = if total_cost > 0.0 {
                total_pnl / total_cost * 100.0
            } else {
                0.0
            };
            let total_color = if total_pnl > 0.0 {
                theme::ZONE_OPTIMAL
            } else if total_pnl < 0.0 {
                theme::ZONE_MISALIGNED
            } else {
                theme::ZONE_NEUTRAL
            };

            column![
                Space::new().height(Length::Fixed(4.0)),
                hdr,
                Column::with_children(pos_rows).spacing(2),
                Space::new().height(Length::Fixed(8.0)),
                row![
                    text(format!("Cost: ${}", helpers::format_compact(total_cost)))
                        .font(font::INTER)
                        .size(theme::text_sm()),
                    text(format!("Value: ${}", helpers::format_compact(total_value)))
                        .font(font::INTER)
                        .size(theme::text_sm()),
                    text(format!(
                        "P&L: {:+.0} ({})",
                        total_pnl,
                        helpers::format_pct(total_pnl_pct)
                    ))
                    .font(font::INTER)
                    .size(theme::text_base())
                    .color(total_color),
                ]
                .spacing(16),
            ]
            .spacing(4)
        } else if self.portfolio.is_empty() {
            column![
                text("No positions tracked yet.").size(theme::text_base()),
                text("Add rows to portfolio_positions via portfolio_seed.sql.")
                    .size(theme::text_sm()),
            ]
            .spacing(4)
        } else {
            let hdr = row![
                text("Ticker").size(theme::text_base()).width(Length::FillPortion(2)),
                text("Shares").size(theme::text_base()).width(Length::FillPortion(2)),
                text("Avg Cost").size(theme::text_base()).width(Length::FillPortion(3)),
                text("Cost Basis").size(theme::text_base()).width(Length::FillPortion(3)),
            ]
            .spacing(8);

            let pos_rows: Vec<Element<Message>> = self
                .portfolio
                .iter()
                .map(|p| {
                    let cost_basis = p.shares * p.avg_cost;
                    row![
                        text(&p.ticker).size(theme::text_base()).width(Length::FillPortion(2)),
                        text(format!("{:.2}", p.shares)).size(theme::text_base()).width(Length::FillPortion(2)),
                        text(helpers::format_price(p.avg_cost as f64)).size(theme::text_base()).width(Length::FillPortion(3)),
                        text(format!("${}", helpers::format_compact(cost_basis as f64))).size(theme::text_base()).width(Length::FillPortion(3)),
                    ]
                    .spacing(8)
                    .into()
                })
                .collect();

            let total_basis: f32 = self.portfolio.iter().map(|p| p.shares * p.avg_cost).sum();
            column![
                Space::new().height(Length::Fixed(4.0)),
                hdr,
                Column::with_children(pos_rows).spacing(2),
                Space::new().height(Length::Fixed(8.0)),
                text(format!("Total cost basis: ${total_basis:.0}")).size(theme::text_base()),
            ]
            .spacing(4)
        }
    }
}
