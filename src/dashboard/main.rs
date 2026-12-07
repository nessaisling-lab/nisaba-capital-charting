mod agents;
mod animation;
mod astrology;
mod backtest;
mod calendar;
mod charts;
mod db;
mod dcf;
mod error;
mod font;
mod gauges;
mod greeks;
mod heatmap;
mod helpers;
mod icons;
mod indicators;
mod notifications;
mod ornaments;
mod patterns;
mod shaders;
mod signals;
mod state;
mod strategy;
mod tabs;
mod theme;
mod update;
mod vault;
mod view;

use state::Dashboard;

pub fn main() -> iced::Result {
    // v11.8.D — Register Windows AppUserModelID before any UI loads so
    // toast notifications work without HRESULT 0x80070005 access denied.
    update::register_app_user_model_id();

    iced::application(Dashboard::new, Dashboard::update, Dashboard::view)
        .title("Nisaba Terminal")
        .subscription(Dashboard::subscription)
        .theme(Dashboard::theme)
        .default_font(font::INTER)
        .font(font::CINZEL_DEC_REG_BYTES)
        .font(font::CINZEL_DEC_BOLD_BYTES)
        .font(font::SPECTRAL_REG_BYTES)
        .font(font::SPECTRAL_BOLD_BYTES)
        .font(font::SPECTRAL_ITALIC_BYTES)
        .font(font::INTER_REGULAR_BYTES)
        .font(font::INTER_SEMIBOLD_BYTES)
        .font(font::MONO_REGULAR_BYTES)
        .font(icons::PHOSPHOR_BYTES)
        .font(icons::PHOSPHOR_BOLD_BYTES)
        .run()
}
