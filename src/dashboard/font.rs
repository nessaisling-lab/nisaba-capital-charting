//! Typography system — "The Ledger" v7.0
//!
//! Four-role type hierarchy inspired by Renaissance book typography:
//!   DISPLAY  — Fraunces: ornate display serif for headings & titles
//!   BODY     — Source Serif 4: readable workhorse serif for body text
//!   INTER    — Inter: clean sans for numeric values & UI controls
//!   MONO     — JetBrains Mono: tabular data columns
//!
//! Fonts are embedded at compile time via `include_bytes!` and loaded into
//! Iced's internal fontdb at startup. Variable fonts (Fraunces, Source Serif 4)
//! provide all weight variants from a single file.
//!
//! All constants are part of the type system design palette and are adopted
//! incrementally across views.
#![allow(dead_code)]

use iced::font::{Family, Stretch, Style, Weight};
use iced::Font;

// ---------------------------------------------------------------------------
// Raw font bytes (embedded at compile time)
// ---------------------------------------------------------------------------

pub const CINZEL_DEC_REG_BYTES: &[u8] =
    include_bytes!("../../assets/fonts/CinzelDecorative-Regular.ttf");

pub const CINZEL_DEC_BOLD_BYTES: &[u8] =
    include_bytes!("../../assets/fonts/CinzelDecorative-Bold.ttf");

pub const SPECTRAL_REG_BYTES: &[u8] = include_bytes!("../../assets/fonts/Spectral-Regular.ttf");

pub const SPECTRAL_BOLD_BYTES: &[u8] = include_bytes!("../../assets/fonts/Spectral-SemiBold.ttf");

pub const SPECTRAL_ITALIC_BYTES: &[u8] = include_bytes!("../../assets/fonts/Spectral-Italic.ttf");

pub const INTER_REGULAR_BYTES: &[u8] = include_bytes!("../../assets/fonts/Inter-Regular.ttf");

pub const INTER_SEMIBOLD_BYTES: &[u8] = include_bytes!("../../assets/fonts/Inter-SemiBold.ttf");

pub const MONO_REGULAR_BYTES: &[u8] =
    include_bytes!("../../assets/fonts/JetBrainsMono-Regular.ttf");

// ---------------------------------------------------------------------------
// Font constants — use these throughout the dashboard
// ---------------------------------------------------------------------------

/// Cinzel Decorative — page titles, section headings, tab labels.
pub const DISPLAY: Font = Font {
    family: Family::Name("Cinzel Decorative"),
    weight: Weight::Normal,
    stretch: Stretch::Normal,
    style: Style::Normal,
};

/// Cinzel Decorative Bold — active tab labels, emphasized headings.
pub const DISPLAY_BOLD: Font = Font {
    family: Family::Name("Cinzel Decorative"),
    weight: Weight::Bold,
    stretch: Stretch::Normal,
    style: Style::Normal,
};

/// Spectral Regular — body text, descriptions, labels.
pub const BODY: Font = Font {
    family: Family::Name("Spectral"),
    weight: Weight::Normal,
    stretch: Stretch::Normal,
    style: Style::Normal,
};

/// Spectral SemiBold — emphasized body text, bold labels.
pub const BODY_BOLD: Font = Font {
    family: Family::Name("Spectral"),
    weight: Weight::Semibold,
    stretch: Stretch::Normal,
    style: Style::Normal,
};

/// Inter Regular — numeric values, prices, scores, percentages.
pub const INTER: Font = Font {
    family: Family::Name("Inter"),
    weight: Weight::Normal,
    stretch: Stretch::Normal,
    style: Style::Normal,
};

/// Inter SemiBold — numeric emphasis, bold data values.
pub const INTER_BOLD: Font = Font {
    family: Family::Name("Inter"),
    weight: Weight::Semibold,
    stretch: Stretch::Normal,
    style: Style::Normal,
};

/// JetBrains Mono — tabular data columns, code-like content.
pub const MONO: Font = Font {
    family: Family::Name("JetBrains Mono"),
    weight: Weight::Normal,
    stretch: Stretch::Normal,
    style: Style::Normal,
};
