//! Hamun-ana's tools — where charts come from. The default source computes charts directly
//! from the reused engine + analytic ephemeris (real math, no database or network), so the
//! loop is deterministic and testable offline. A deployment can implement [`ChartSource`] over
//! the read-only sidecar instead, unchanged above it.

use crate::agents::types::{AspectHit, BirthMoment, ToolCall};
use chrono::{Datelike, NaiveDate};
use crate::agents::engine::{compute_chart, find_aspect, score_synastry_aspect, NatalChart};
use crate::astrology::ephemeris_engine::{julian_day, AnalyticBackend};

/// Orb (degrees) for counting a cross-aspect — matches the sidecar's synastry orb.
pub const SYNASTRY_ORB: f64 = 6.0;

/// The seam Hamun-ana measures through. Three operations: build a chart, cross-aspect two charts,
/// and build the transiting sky for a day — the same three tools the sidecar exposes
/// (`/chart`, `/synastry`, `/transits`).
pub trait ChartSource {
    fn chart(&self, birth: &BirthMoment) -> NatalChart;
    fn synastry(&self, a: &NatalChart, b: &NatalChart) -> Vec<AspectHit>;

    /// The transiting sky for a calendar day — bodies only (no angles), at noon UT. Transit
    /// longitudes are geocentric and location-independent, so a planet-to-natal-planet read needs
    /// no birth place or time. Same recipe as the sidecar's `/transits/:date`.
    fn transits(&self, date: NaiveDate) -> NatalChart;
}

/// Default source: the reused interpretation engine over the pure-Rust analytic ephemeris.
pub struct EngineChartSource {
    pub orb: f64,
}

impl Default for EngineChartSource {
    fn default() -> Self {
        Self { orb: SYNASTRY_ORB }
    }
}

impl ChartSource for EngineChartSource {
    fn chart(&self, birth: &BirthMoment) -> NatalChart {
        let (jd, time_known) = birth.julian_day_ut();
        compute_chart(&AnalyticBackend, jd, birth.lat, birth.lon, time_known)
    }

    fn synastry(&self, a: &NatalChart, b: &NatalChart) -> Vec<AspectHit> {
        let mut hits = Vec::new();
        for pa in &a.bodies {
            for pb in &b.bodies {
                if let Some((aspect, orb)) = find_aspect(pa.longitude, pb.longitude, self.orb) {
                    // Signed contribution computed where the bodies and signs are live, then cached
                    // on the hit so scoring/theming stay pure vector reductions downstream.
                    let weight = score_synastry_aspect(
                        pa.body, pa.sign, pb.body, pb.sign, aspect, orb, self.orb,
                    );
                    hits.push(AspectHit {
                        body_a: pa.body.name().to_string(),
                        body_b: pb.body.name().to_string(),
                        aspect: aspect.name().to_string(),
                        orb: (orb * 100.0).round() / 100.0,
                        harmonious: aspect.is_harmonious(),
                        weight,
                    });
                }
            }
        }
        hits.sort_by(|x, y| x.orb.total_cmp(&y.orb));
        hits
    }

    fn transits(&self, date: NaiveDate) -> NatalChart {
        // Noon UT is fixed by the date parameter — nothing reads the system clock. Location and
        // time are irrelevant to planet-to-planet transits, so lat/lon are 0 and angles withheld.
        let jd = julian_day(date.year(), date.month(), date.day(), 12.0);
        compute_chart(&AnalyticBackend, jd, 0.0, 0.0, false)
    }
}

/// Hamun-ana's sequencing decision — *which* tools to call, in order, to measure a choice. This is
/// the seam a real local model (Qwen via Ollama) sits in. The chart math is always exact and
/// deterministic; the measurer only decides (and records) the plan, so it can never corrupt a number.
/// The one true contract is `get_chart(you) → get_chart(choice) → get_synastry(you, choice)`.
pub trait Measurer {
    fn sequence(&self, ticker: &str) -> Vec<ToolCall>;
}

/// The one correct measurement sequence for a choice.
pub fn expected_sequence(ticker: &str) -> Vec<ToolCall> {
    vec![
        ToolCall::GetChart("you".to_string()),
        ToolCall::GetChart(ticker.to_string()),
        ToolCall::GetSynastry("you".to_string(), ticker.to_string()),
    ]
}

/// The default measurer — emits the fixed, correct sequence with no model. Used in CI and by default.
#[derive(Default)]
pub struct DeterministicMeasurer;

impl Measurer for DeterministicMeasurer {
    fn sequence(&self, ticker: &str) -> Vec<ToolCall> {
        expected_sequence(ticker)
    }
}

/// Lets a boxed measurer be used wherever a `Measurer` is expected (runtime selection).
impl Measurer for Box<dyn Measurer> {
    fn sequence(&self, ticker: &str) -> Vec<ToolCall> {
        (**self).sequence(ticker)
    }
}
