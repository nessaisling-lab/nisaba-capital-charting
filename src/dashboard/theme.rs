//! Theme system — "The Ledger" v7.0
//!
//! 24-stage circadian palette with smooth hourly interpolation.
//! Light mode: aged parchment tones (dawn gold → midday bright → dusk amber → night sepia).
//! Dark mode: leather-bound tones (dawn walnut → midday oak → dusk mahogany → night deep leather).
//!
//! A global RwLock<LedgerPalette> is updated every 30s on Tick and read by
//! all semantic color functions. Canvas widgets get the palette automatically.
#![allow(dead_code)]

use chrono::Timelike;
use iced::Color;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::RwLock;

// ═══════════════════════════════════════════════════════════════════════════
// Theme mode — user-selectable, persisted in settings
// ═══════════════════════════════════════════════════════════════════════════

/// User-selectable theme mode. Cycles: Auto → Parchment → Leather → Auto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    /// Circadian: Parchment by day (hours 6-18), Leather by night.
    Auto,
    /// Always light — aged parchment, still shifts through 24 stages.
    Parchment,
    /// Always dark — leather-bound, still shifts through 24 stages.
    Leather,
}

impl ThemeMode {
    pub fn next(self) -> Self {
        match self {
            Self::Auto => Self::Parchment,
            Self::Parchment => Self::Leather,
            Self::Leather => Self::Auto,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Parchment => "Parchment",
            Self::Leather => "Leather",
        }
    }
    /// Whether this mode resolves to dark at the given hour.
    pub fn is_dark(self, hour: u32) -> bool {
        match self {
            Self::Auto => !(6..=18).contains(&hour),
            Self::Parchment => false,
            Self::Leather => true,
        }
    }
}

impl Default for ThemeMode {
    fn default() -> Self {
        Self::Parchment
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// LedgerPalette — 11 semantic color channels
// ═══════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Copy)]
pub struct LedgerPalette {
    pub bg: Color,          // page background
    pub surface: Color,     // card/panel background
    pub ink: Color,         // primary text
    pub ink_soft: Color,    // secondary text
    pub ink_faint: Color,   // disabled/muted text
    pub rule: Color,        // subtle dividers
    pub rule_strong: Color, // bold dividers
    pub accent: Color,      // primary action color
    pub gold: Color,        // astro/highlight accent
    pub bullish: Color,     // positive / green
    pub bearish: Color,     // negative / red
}

// ═══════════════════════════════════════════════════════════════════════════
// Color interpolation
// ═══════════════════════════════════════════════════════════════════════════

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: lerp(a.r, b.r, t),
        g: lerp(a.g, b.g, t),
        b: lerp(a.b, b.b, t),
        a: lerp(a.a, b.a, t),
    }
}

fn lerp_palette(a: &LedgerPalette, b: &LedgerPalette, t: f32) -> LedgerPalette {
    LedgerPalette {
        bg: lerp_color(a.bg, b.bg, t),
        surface: lerp_color(a.surface, b.surface, t),
        ink: lerp_color(a.ink, b.ink, t),
        ink_soft: lerp_color(a.ink_soft, b.ink_soft, t),
        ink_faint: lerp_color(a.ink_faint, b.ink_faint, t),
        rule: lerp_color(a.rule, b.rule, t),
        rule_strong: lerp_color(a.rule_strong, b.rule_strong, t),
        accent: lerp_color(a.accent, b.accent, t),
        gold: lerp_color(a.gold, b.gold, t),
        bullish: lerp_color(a.bullish, b.bullish, t),
        bearish: lerp_color(a.bearish, b.bearish, t),
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// 8 anchor palettes — 4 parchment (light) + 4 leather (dark)
//
// Parchment colors derived from the Berkshire Hathaway redesign CSS variables.
// Leather colors designed to complement: warm walnut/oak/mahogany family.
// ═══════════════════════════════════════════════════════════════════════════

// Helper: convert hex to Color at compile time
const fn hex(r: u8, g: u8, b: u8) -> Color {
    Color {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: 1.0,
    }
}

// ── Parchment (light mode) anchors ──────────────────────────────────────

const PARCHMENT_DAWN: LedgerPalette = LedgerPalette {
    bg: hex(0xf4, 0xec, 0xdc),        // #f4ecdc — alabaster
    surface: hex(0xfd, 0xfa, 0xf2),   // #fdfaf2 — parchment
    ink: hex(0x2a, 0x20, 0x17),       // #2a2017 — ink
    ink_soft: hex(0x5d, 0x51, 0x42),  // #5d5142 — ink-soft
    ink_faint: hex(0x8d, 0x7f, 0x6a), // #8d7f6a — ink-faint
    rule: Color {
        r: 42.0 / 255.0,
        g: 32.0 / 255.0,
        b: 23.0 / 255.0,
        a: 0.12,
    }, // --line
    rule_strong: hex(0x2a, 0x20, 0x17), // ink
    accent: hex(0x27, 0x40, 0x8b),    // #27408b — lapis
    gold: hex(0xa9, 0x76, 0x0f),      // #a9760f — gold
    bullish: hex(0x2f, 0x7d, 0x57),   // #2f7d57 — malachite
    bearish: hex(0xb1, 0x45, 0x2c),   // #b1452c — carnelian
};

const PARCHMENT_DAY: LedgerPalette = LedgerPalette {
    bg: hex(0xf4, 0xec, 0xdc),        // #f4ecdc — alabaster
    surface: hex(0xfd, 0xfa, 0xf2),   // #fdfaf2 — parchment
    ink: hex(0x2a, 0x20, 0x17),       // #2a2017 — ink
    ink_soft: hex(0x5d, 0x51, 0x42),  // #5d5142 — ink-soft
    ink_faint: hex(0x8d, 0x7f, 0x6a), // #8d7f6a — ink-faint
    rule: Color {
        r: 42.0 / 255.0,
        g: 32.0 / 255.0,
        b: 23.0 / 255.0,
        a: 0.12,
    }, // --line
    rule_strong: hex(0x2a, 0x20, 0x17), // ink
    accent: hex(0x27, 0x40, 0x8b),    // #27408b — lapis
    gold: hex(0xa9, 0x76, 0x0f),      // #a9760f — gold
    bullish: hex(0x2f, 0x7d, 0x57),   // #2f7d57 — malachite
    bearish: hex(0xb1, 0x45, 0x2c),   // #b1452c — carnelian
};

const PARCHMENT_DUSK: LedgerPalette = LedgerPalette {
    bg: hex(0xf4, 0xec, 0xdc),        // #f4ecdc — alabaster
    surface: hex(0xfd, 0xfa, 0xf2),   // #fdfaf2 — parchment
    ink: hex(0x2a, 0x20, 0x17),       // #2a2017 — ink
    ink_soft: hex(0x5d, 0x51, 0x42),  // #5d5142 — ink-soft
    ink_faint: hex(0x8d, 0x7f, 0x6a), // #8d7f6a — ink-faint
    rule: Color {
        r: 42.0 / 255.0,
        g: 32.0 / 255.0,
        b: 23.0 / 255.0,
        a: 0.12,
    }, // --line
    rule_strong: hex(0x2a, 0x20, 0x17), // ink
    accent: hex(0x27, 0x40, 0x8b),    // #27408b — lapis
    gold: hex(0xa9, 0x76, 0x0f),      // #a9760f — gold
    bullish: hex(0x2f, 0x7d, 0x57),   // #2f7d57 — malachite
    bearish: hex(0xb1, 0x45, 0x2c),   // #b1452c — carnelian
};

const PARCHMENT_NIGHT: LedgerPalette = LedgerPalette {
    bg: hex(0xf4, 0xec, 0xdc),        // #f4ecdc — alabaster
    surface: hex(0xfd, 0xfa, 0xf2),   // #fdfaf2 — parchment
    ink: hex(0x2a, 0x20, 0x17),       // #2a2017 — ink
    ink_soft: hex(0x5d, 0x51, 0x42),  // #5d5142 — ink-soft
    ink_faint: hex(0x8d, 0x7f, 0x6a), // #8d7f6a — ink-faint
    rule: Color {
        r: 42.0 / 255.0,
        g: 32.0 / 255.0,
        b: 23.0 / 255.0,
        a: 0.12,
    }, // --line
    rule_strong: hex(0x2a, 0x20, 0x17), // ink
    accent: hex(0x27, 0x40, 0x8b),    // #27408b — lapis
    gold: hex(0xa9, 0x76, 0x0f),      // #a9760f — gold
    bullish: hex(0x2f, 0x7d, 0x57),   // #2f7d57 — malachite
    bearish: hex(0xb1, 0x45, 0x2c),   // #b1452c — carnelian
};

// ── Leather (dark mode) anchors ─────────────────────────────────────────
// v12.4 — Aligned to the Nisaba Terminal App Mockup (Premium Dark Theme)

const LEATHER_DAWN: LedgerPalette = LedgerPalette {
    bg: hex(0x0a, 0x0a, 0x0c),       // --bg-dark
    surface: hex(0x12, 0x12, 0x16),  // --bg-panel
    ink: hex(0xf0, 0xf0, 0xf5),      // --text-main
    ink_soft: hex(0x8b, 0x8b, 0x9e), // --text-muted
    ink_faint: Color {
        r: 139.0 / 255.0,
        g: 139.0 / 255.0,
        b: 158.0 / 255.0,
        a: 0.5,
    },
    rule: Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 0.08,
    }, // --border-subtle
    rule_strong: Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 0.15,
    },
    accent: hex(0x4a, 0x90, 0xe2),  // --accent-blue
    gold: hex(0xd4, 0xaf, 0x37),    // --accent-gold
    bullish: hex(0x2e, 0xcc, 0x71), // --accent-green
    bearish: hex(0xe7, 0x4c, 0x3c), // --accent-red
};

const LEATHER_DAY: LedgerPalette = LedgerPalette {
    bg: hex(0x0a, 0x0a, 0x0c),
    surface: hex(0x12, 0x12, 0x16),
    ink: hex(0xf0, 0xf0, 0xf5),
    ink_soft: hex(0x8b, 0x8b, 0x9e),
    ink_faint: Color {
        r: 139.0 / 255.0,
        g: 139.0 / 255.0,
        b: 158.0 / 255.0,
        a: 0.5,
    },
    rule: Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 0.08,
    },
    rule_strong: Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 0.15,
    },
    accent: hex(0x4a, 0x90, 0xe2),
    gold: hex(0xd4, 0xaf, 0x37),
    bullish: hex(0x2e, 0xcc, 0x71),
    bearish: hex(0xe7, 0x4c, 0x3c),
};

const LEATHER_DUSK: LedgerPalette = LedgerPalette {
    bg: hex(0x0a, 0x0a, 0x0c),
    surface: hex(0x12, 0x12, 0x16),
    ink: hex(0xf0, 0xf0, 0xf5),
    ink_soft: hex(0x8b, 0x8b, 0x9e),
    ink_faint: Color {
        r: 139.0 / 255.0,
        g: 139.0 / 255.0,
        b: 158.0 / 255.0,
        a: 0.5,
    },
    rule: Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 0.08,
    },
    rule_strong: Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 0.15,
    },
    accent: hex(0x4a, 0x90, 0xe2),
    gold: hex(0xd4, 0xaf, 0x37),
    bullish: hex(0x2e, 0xcc, 0x71),
    bearish: hex(0xe7, 0x4c, 0x3c),
};

const LEATHER_NIGHT: LedgerPalette = LedgerPalette {
    bg: hex(0x0a, 0x0a, 0x0c),
    surface: hex(0x12, 0x12, 0x16),
    ink: hex(0xf0, 0xf0, 0xf5),
    ink_soft: hex(0x8b, 0x8b, 0x9e),
    ink_faint: Color {
        r: 139.0 / 255.0,
        g: 139.0 / 255.0,
        b: 158.0 / 255.0,
        a: 0.5,
    },
    rule: Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 0.08,
    },
    rule_strong: Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 0.15,
    },
    accent: hex(0x4a, 0x90, 0xe2),
    gold: hex(0xd4, 0xaf, 0x37),
    bullish: hex(0x2e, 0xcc, 0x71),
    bearish: hex(0xe7, 0x4c, 0x3c),
};

// ═══════════════════════════════════════════════════════════════════════════
// Palette computation — hour + mode → interpolated palette
// ═══════════════════════════════════════════════════════════════════════════

/// Compute the palette for a given hour (0-23) and dark/light mode.
///
/// Interpolation curve:
///   5..8:  lerp(dawn → day)
///   8..17: hold day
///  17..20: lerp(day → dusk)
///  20..23: lerp(dusk → night)
///  23..5:  hold night
pub fn compute_palette(hour: u32, dark: bool) -> LedgerPalette {
    let (dawn, day, dusk, night) = if dark {
        (&LEATHER_DAWN, &LEATHER_DAY, &LEATHER_DUSK, &LEATHER_NIGHT)
    } else {
        (
            &PARCHMENT_DAWN,
            &PARCHMENT_DAY,
            &PARCHMENT_DUSK,
            &PARCHMENT_NIGHT,
        )
    };

    match hour {
        5..=7 => lerp_palette(dawn, day, (hour - 5) as f32 / 3.0),
        8..=16 => *day,
        17..=19 => lerp_palette(day, dusk, (hour - 17) as f32 / 3.0),
        20..=22 => lerp_palette(dusk, night, (hour - 20) as f32 / 3.0),
        _ => *night, // 23, 0..4
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Global palette cache — RwLock, updated on Tick
// ═══════════════════════════════════════════════════════════════════════════

static PALETTE: RwLock<Option<LedgerPalette>> = RwLock::new(None);

/// Read the current palette. Falls back to Parchment Day if uninitialized.
pub fn palette() -> LedgerPalette {
    PALETTE
        .read()
        .ok()
        .and_then(|guard| *guard)
        .unwrap_or(PARCHMENT_DAY)
}

/// Update the global palette cache. Called from Tick subscription and theme changes.
pub fn update_palette(hour: u32, dark: bool) {
    let p = compute_palette(hour, dark);
    if let Ok(mut guard) = PALETTE.write() {
        *guard = Some(p);
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Iced theme construction
// ═══════════════════════════════════════════════════════════════════════════

/// Build an iced::Theme from the current palette.
pub fn iced_theme(mode: ThemeMode, hour: u32) -> iced::Theme {
    let dark = mode.is_dark(hour);
    update_palette(hour, dark);
    let p = compute_palette(hour, dark);
    iced::Theme::custom(
        String::from("Ledger"),
        iced::theme::Palette {
            background: p.bg,
            text: p.ink,
            primary: p.accent,
            success: p.bullish,
            danger: p.bearish,
            warning: p.gold,
        },
    )
}

/// Whether the active theme is dark (checks palette background luminance).
pub fn is_dark(theme: &iced::Theme) -> bool {
    let bg = theme.palette().background;
    (bg.r + bg.g + bg.b) / 3.0 < 0.5
}

/// Get the current system clock hour.
pub fn current_hour() -> u32 {
    chrono::Local::now().hour()
}

// ═══════════════════════════════════════════════════════════════════════════
// Type scale — 1.25x (major third) based on 15px body
// 11 → 14 → 15 → 18 → 21 → 28
//
// Runtime-adjustable via set_font_scale(). Presets:
//   Compact 0.85 | Default 1.0 | Large 1.15 | XL 1.35
// ═══════════════════════════════════════════════════════════════════════════

static FONT_SCALE_X100: AtomicU32 = AtomicU32::new(100);
static VIEWPORT_WIDTH: AtomicU32 = AtomicU32::new(1280);

/// Set the global font scale factor (1.0 = default).
pub fn set_font_scale(scale: f32) {
    FONT_SCALE_X100.store((scale * 100.0) as u32, Ordering::Relaxed);
}

/// Get the current font scale factor.
pub fn font_scale() -> f32 {
    FONT_SCALE_X100.load(Ordering::Relaxed) as f32 / 100.0
}

/// Set the viewport width for responsive scaling.
pub fn set_viewport_width(width: f32) {
    VIEWPORT_WIDTH.store(width as u32, Ordering::Relaxed);
}

/// Viewport-aware scale multiplier.
fn viewport_scale() -> f32 {
    let w = VIEWPORT_WIDTH.load(Ordering::Relaxed);
    if w < 1024 {
        0.85
    } else if w < 1440 {
        1.0
    } else if w < 1920 {
        1.05
    } else {
        1.1
    }
}

fn s(base: f32) -> f32 {
    base * font_scale() * viewport_scale()
}

pub fn text_xs() -> f32 {
    s(11.0)
} // sparkline dates, legend labels
pub fn text_sm() -> f32 {
    s(14.0)
} // table headers, gauge labels, captions
pub fn text_base() -> f32 {
    s(15.0)
} // body text, data values
pub fn text_md() -> f32 {
    s(18.0)
} // secondary section headings
pub fn text_lg() -> f32 {
    s(21.0)
} // primary section headings
pub fn text_2xl() -> f32 {
    s(28.0)
} // page title

/// v11.5.B6 — scaled-width helper. Wrap any base pixel width that holds
/// text so that fixed columns and cells grow with the font scale and
/// viewport, preventing clipping at Large/XL settings.
pub fn sw(base: f32) -> f32 {
    base * font_scale() * viewport_scale()
}

// ═══════════════════════════════════════════════════════════════════════════
// Spacing rhythm — derived from BH redesign spatial language
// Base: 8px, progression: 4 / 8 / 16 / 24 / 40
// ═══════════════════════════════════════════════════════════════════════════

pub const SPACE_XS: f32 = 4.0; // tight: inline icon gaps
pub const SPACE_SM: f32 = 8.0; // compact: row items, card internal
pub const SPACE_MD: f32 = 16.0; // standard: between related elements
pub const SPACE_LG: f32 = 24.0; // section: between content blocks
pub const SPACE_XL: f32 = 40.0; // section padding: major areas

/// Max content width — BH redesign: 1240px
pub const MAX_WIDTH: f32 = 1240.0;

/// Border radii
pub const RADIUS_CARD: f32 = 8.0;

// ═══════════════════════════════════════════════════════════════════════════
// Semantic color functions — read from the global palette cache
//
// The `_theme` parameter is kept for API compatibility (canvas widgets pass
// it in draw()). The function bodies read from the global cache instead.
// ═══════════════════════════════════════════════════════════════════════════

pub fn canvas_bg(_theme: &iced::Theme) -> Color {
    palette().bg
}

pub fn surface(_theme: &iced::Theme) -> Color {
    palette().surface
}

pub fn fg(_theme: &iced::Theme) -> Color {
    palette().ink
}

pub fn fg_dim(_theme: &iced::Theme) -> Color {
    palette().ink_soft
}

pub fn fg_muted(_theme: &iced::Theme) -> Color {
    palette().ink_faint
}

pub fn label_color(_theme: &iced::Theme) -> Color {
    palette().ink_soft
}

pub fn grid_line(_theme: &iced::Theme) -> Color {
    Color {
        a: 0.25,
        ..palette().rule
    }
}

pub fn sign_color(_theme: &iced::Theme) -> Color {
    palette().ink_faint
}

pub fn ring_dim(_theme: &iced::Theme) -> Color {
    Color {
        a: 0.25,
        ..palette().rule
    }
}

/// Accent color for primary actions and highlights.
pub fn accent(_theme: &iced::Theme) -> Color {
    palette().accent
}

/// Bullish / positive color.
pub fn bullish(_theme: &iced::Theme) -> Color {
    palette().bullish
}

/// Bearish / negative color.
pub fn bearish(_theme: &iced::Theme) -> Color {
    palette().bearish
}

/// Astro / gold accent.
pub fn gold(_theme: &iced::Theme) -> Color {
    palette().gold
}

// ═══════════════════════════════════════════════════════════════════════════
// Chart accent colors — domain-specific, do NOT shift with circadian
//
// These encode data meaning (bullish/bearish, score zones, astrology) and
// must remain constant so the user can learn their significance.
// ═══════════════════════════════════════════════════════════════════════════

pub const ACCENT_BLUE: Color = Color {
    r: 0.537,
    g: 0.706,
    b: 0.980,
    a: 1.0,
};
pub const ACCENT_BLUE_FILL: Color = Color {
    r: 0.537,
    g: 0.706,
    b: 0.980,
    a: 0.15,
};
pub const SMA20_ORANGE: Color = Color {
    r: 1.0,
    g: 0.55,
    b: 0.1,
    a: 0.85,
};
pub const SMA50_YELLOW: Color = Color {
    r: 1.0,
    g: 0.85,
    b: 0.2,
    a: 0.7,
};
pub const BB_BLUE: Color = Color {
    r: 0.4,
    g: 0.7,
    b: 1.0,
    a: 0.35,
};
pub const SPARKLINE_BLUE: Color = Color {
    r: 0.4,
    g: 0.8,
    b: 1.0,
    a: 1.0,
};

// Natal wheel
pub const NATAL_GOLD: Color = Color {
    r: 0.95,
    g: 0.80,
    b: 0.20,
    a: 1.0,
};
pub const NATAL_GOLD_DIM: Color = Color {
    r: 0.95,
    g: 0.80,
    b: 0.20,
    a: 0.90,
};
pub const NATAL_GOLD_LABEL: Color = Color {
    r: 0.95,
    g: 0.80,
    b: 0.20,
    a: 0.50,
};
pub const TRANSIT_BLUE: Color = Color {
    r: 0.35,
    g: 0.70,
    b: 1.0,
    a: 0.90,
};
pub const TRANSIT_BLUE_LABEL: Color = Color {
    r: 0.35,
    g: 0.70,
    b: 1.0,
    a: 0.50,
};
pub const RETROGRADE_RED: Color = Color {
    r: 1.0,
    g: 0.5,
    b: 0.5,
    a: 0.90,
};

// Score zones
pub const ZONE_MISALIGNED: Color = Color {
    r: 0.9,
    g: 0.2,
    b: 0.2,
    a: 1.0,
};
pub const ZONE_UNFAVORABLE: Color = Color {
    r: 0.85,
    g: 0.45,
    b: 0.1,
    a: 1.0,
};
pub const ZONE_NEUTRAL: Color = Color {
    r: 0.6,
    g: 0.6,
    b: 0.6,
    a: 1.0,
};
pub const ZONE_FAVORABLE: Color = Color {
    r: 0.2,
    g: 0.65,
    b: 0.9,
    a: 1.0,
};
pub const ZONE_OPTIMAL: Color = Color {
    r: 0.0,
    g: 0.78,
    b: 0.35,
    a: 1.0,
};

// Gauge zones
pub const GAUGE_EXTREME_FEAR: (f32, f32, f32) = (0.85, 0.12, 0.12);
pub const GAUGE_FEAR: (f32, f32, f32) = (0.95, 0.48, 0.08);
pub const GAUGE_NEUTRAL: (f32, f32, f32) = (0.90, 0.86, 0.08);
pub const GAUGE_GREED: (f32, f32, f32) = (0.52, 0.86, 0.10);
pub const GAUGE_EXTREME_GREED: (f32, f32, f32) = (0.10, 0.76, 0.10);

// Sparkline zone bands
pub const SPARK_ZONE_MIS: Color = Color {
    r: 0.8,
    g: 0.1,
    b: 0.1,
    a: 0.18,
};
pub const SPARK_ZONE_UNF: Color = Color {
    r: 0.8,
    g: 0.4,
    b: 0.0,
    a: 0.18,
};
pub const SPARK_ZONE_NEU: Color = Color {
    r: 0.8,
    g: 0.8,
    b: 0.0,
    a: 0.18,
};
pub const SPARK_ZONE_FAV: Color = Color {
    r: 0.2,
    g: 0.7,
    b: 0.2,
    a: 0.18,
};
pub const SPARK_ZONE_OPT: Color = Color {
    r: 0.0,
    g: 0.9,
    b: 0.4,
    a: 0.18,
};

// Grimoire frame (v7.3)
pub const GRIMOIRE_SPINE: Color = Color {
    r: 0.12,
    g: 0.09,
    b: 0.06,
    a: 1.0,
};
pub const GRIMOIRE_STITCH: Color = Color {
    r: 0.30,
    g: 0.24,
    b: 0.16,
    a: 0.6,
};
pub const GRIMOIRE_TAB_SHADOW: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.3,
};

/// Dark version of current palette bg — the "desk" behind the book.
/// Tuned v7.5: warmer/brighter for Leather, avoids LCD purple on dark panels.
pub fn grimoire_outer_bg() -> Color {
    let p = palette();
    Color {
        r: p.bg.r * 0.25,
        g: p.bg.g * 0.22,
        b: p.bg.b * 0.18,
        a: 1.0,
    }
}

// Aspect colors (natal wheel)
pub const ASPECT_CONJUNCTION: Color = Color {
    r: 1.0,
    g: 0.9,
    b: 0.3,
    a: 0.18,
};
pub const ASPECT_SEXTILE: Color = Color {
    r: 0.3,
    g: 1.0,
    b: 0.5,
    a: 0.15,
};
pub const ASPECT_SQUARE: Color = Color {
    r: 1.0,
    g: 0.3,
    b: 0.3,
    a: 0.15,
};
pub const ASPECT_TRINE: Color = Color {
    r: 0.3,
    g: 0.7,
    b: 1.0,
    a: 0.18,
};
