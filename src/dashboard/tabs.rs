//! Tab navigation system — Astrology as the flagship first tab.
//!
//! The dashboard uses an 8-tab layout. Astrology is the default and primary tab
//! because it's THE product differentiator. Everything else exists to verify
//! and contextualize the astrological signal.

use crate::icons::{self, IconData};

/// The eight dashboard tabs, in display order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    /// PRIMARY: natal wheel, horoscope reading, transits, moon phase, Top 5/Bottom 5
    Astrology,
    /// Gauges + chart + sparkline + indicators + signal intelligence
    Overview,
    /// Scored universe + alerts + Top 5/Bottom 5 (future: full explorer)
    Universe,
    /// P/E, P/B, EV/EBITDA, DCF (v2.2: agents)
    Fundamentals,
    /// News + 8-K + insider trades + earnings + holdings
    Research,
    /// Portfolio positions + macro strip
    Portfolio,
    /// Paper trading simulation track record
    PaperTrail,
    /// v11.5.E — Wikipedia summaries per ticker
    Encyclopedia,
    /// v11.9 — Settings panel restored to own-tab (was modal in v11.5.B5)
    Settings,
}

impl Tab {
    /// All tabs in display order. v11.5.B5: Settings dropped — modal-only.
    /// v11.6.A: Encyclopedia dropped from tab strip — reachable via the
    /// info-circle icon next to the ticker hero. Variant retained so the
    /// view dispatch + TabSelected handler still resolve.
    pub fn all() -> &'static [Tab] {
        &[
            Tab::Astrology,
            Tab::Overview,
            Tab::Universe,
            Tab::Fundamentals,
            Tab::Research,
            Tab::Portfolio,
            Tab::PaperTrail,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Tab::Astrology => "Astrology",
            Tab::Overview => "Overview",
            Tab::Universe => "Universe",
            Tab::Fundamentals => "Fundamentals",
            Tab::Research => "Research",
            Tab::Portfolio => "Portfolio",
            Tab::PaperTrail => "Paper Trail",
            Tab::Encyclopedia => "Encyclopedia",
            Tab::Settings => "Settings",
        }
    }

    /// Index of this tab in the display order.
    pub fn index(self) -> usize {
        Tab::all().iter().position(|&t| t == self).unwrap_or(0)
    }

    /// Phosphor icon codepoint for this tab.
    pub fn icon(self) -> IconData {
        match self {
            Tab::Astrology => IconData::Svg(icons::DIVINESHEAF_SVG),
            Tab::Overview => IconData::Svg(icons::TABLET_SVG),
            Tab::Universe => IconData::Svg(icons::DINGIR_SVG),
            Tab::Fundamentals => IconData::Svg(icons::GRAIN_SVG),
            Tab::Research => IconData::Svg(icons::STYLUS_SVG),
            Tab::Portfolio => IconData::Svg(icons::CADUCEUS_SVG),
            Tab::PaperTrail => IconData::Svg(icons::GRAIN_SVG),
            Tab::Encyclopedia => IconData::Svg(icons::NAGA_SVG),
            Tab::Settings => IconData::Phosphor(icons::GEAR),
        }
    }
}
