//! Canvas-rendered decorative ornaments for the Grimoire UI (v7.3+).
//!
//! Widgets that transform the book layout from restyled containers
//! into a video game grimoire:
//! - BookSpine: vertical binding strip with cross-stitch marks

//! - TabSparkle: gold particle burst on tab hover (v7.6)

use iced::mouse;
use iced::widget::canvas::{self};
use iced::{Color, Point, Rectangle};

use crate::state::Message;
use crate::theme;

// ═══════════════════════════════════════════════════════════════════════════
// ShootingStar — v11.8.F. Streaking comet with fading trail. Replaces the
// particle-puff sparkles inside the fetching pill per user request: "Like
// a shooting star kind of motif. Something of that nature."
// ═══════════════════════════════════════════════════════════════════════════

pub struct ShootingStar {
    pub time: f32,
}

impl canvas::Program<Message> for ShootingStar {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let p = theme::palette();
        let w = bounds.width;
        let h = bounds.height;

        // Two stars phased 0.5 cycle apart so there's always at least one
        // streak visible. Each completes a left→right pass over 1.6s,
        // then dwells off-screen briefly before re-entering.
        let cycle = 1.6_f32;
        for phase_offset in [0.0_f32, cycle * 0.5] {
            let local = ((self.time + phase_offset) % cycle) / cycle; // 0..1
                                                                      // Star x slides 0..1.2 (extra 0.2 so trail can exit cleanly)
            let star_x = local * 1.2 * w;
            // Slight downward arc — y dips through the bar
            let arc = ((local - 0.5) * 4.0).powi(2) - 1.0; // parabola, min -1 at 0.5
            let star_y = h * 0.5 + arc * h * 0.15;

            // Trail: 8 segments fading from full alpha back along travel
            let trail_segments = 8;
            let trail_len = w * 0.18;
            for seg in 0..trail_segments {
                let t = seg as f32 / trail_segments as f32;
                let seg_x = star_x - t * trail_len;
                let seg_y = star_y; // trail follows the head's y
                let seg_alpha = (1.0 - t) * 0.85;
                if seg_x < 0.0 || seg_x > w {
                    continue;
                }
                let dot = canvas::Path::circle(Point::new(seg_x, seg_y), 1.4 - 1.0 * t);
                frame.fill(
                    &dot,
                    Color {
                        a: seg_alpha,
                        ..p.gold
                    },
                );
            }

            // Bright head
            if star_x >= 0.0 && star_x <= w {
                let head_color = Color {
                    r: 1.0,
                    g: 0.97,
                    b: 0.85,
                    a: 1.0,
                };
                let head = canvas::Path::circle(Point::new(star_x, star_y), 1.8);
                frame.fill(&head, head_color);
                // 4-point cross-flare for sparkle
                let r = 4.0;
                let cross = canvas::Path::new(|b| {
                    b.move_to(Point::new(star_x - r, star_y));
                    b.line_to(Point::new(star_x + r, star_y));
                    b.move_to(Point::new(star_x, star_y - r));
                    b.line_to(Point::new(star_x, star_y + r));
                });
                frame.stroke(
                    &cross,
                    canvas::Stroke {
                        style: canvas::Style::Solid(Color {
                            a: 0.7,
                            ..head_color
                        }),
                        width: 1.0,
                        line_cap: canvas::LineCap::Round,
                        ..Default::default()
                    },
                );
            }
        }

        vec![frame.into_geometry()]
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// TabSparkle — gold particle burst on tab hover (20×16px)
// v9.0: 8 particles, varied sizes, gravity drift, faster burst + longer fade
// ═══════════════════════════════════════════════════════════════════════════

pub struct TabSparkle {
    pub alpha: f32, // 0.0–1.0 driven by tab_hover_progress
    pub seed: u32,  // per-tab seed for particle positions
}

impl canvas::Program<Message> for TabSparkle {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        if self.alpha < 0.01 {
            return vec![];
        }
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let p = theme::palette();
        let w = bounds.width;
        let h = bounds.height;

        // v11.6.G — 12 particles (up from 8), bigger sizes, gold + soft-white
        // mix, brighter alpha. User: "make it like a little star or sparkly
        // animation so you can see it more visibly."
        let particles: [(f32, f32, f32, bool); 12] = [
            (0.08, 0.20, 3.5, true),
            (0.22, 0.55, 2.4, false),
            (0.36, 0.18, 4.2, true),
            (0.50, 0.62, 2.8, false),
            (0.62, 0.30, 3.0, true),
            (0.74, 0.78, 2.2, false),
            (0.85, 0.40, 4.5, true),
            (0.92, 0.20, 2.0, false),
            (0.18, 0.82, 3.2, false),
            (0.40, 0.45, 5.0, true),
            (0.58, 0.85, 2.6, false),
            (0.78, 0.55, 3.8, true),
        ];

        let soft_white = Color {
            r: 1.0,
            g: 0.95,
            b: 0.82,
            a: 1.0,
        };

        for (i, &(fx, fy, size, is_gold)) in particles.iter().enumerate() {
            let delay = i as f32 * 0.05; // tighter stagger (was 0.08)
            let particle_alpha = ((self.alpha - delay) * 5.0).clamp(0.0, 1.0); // 5× fade-in (was 4×)
            if particle_alpha < 0.01 {
                continue;
            }

            let seed_f = (self
                .seed
                .wrapping_mul(2654435761_u32.wrapping_add(i as u32)))
                as f32
                / u32::MAX as f32;
            let px = (fx + seed_f * 0.2 - 0.1).clamp(0.05, 0.95) * w;
            let gravity = self.alpha * 2.5;
            let py = ((fy + seed_f * 0.15 - 0.075).clamp(0.05, 0.95) * h) + gravity;

            // 4-pointed star sparkle (cross of two lines) for the bigger
            // gold particles; circles for the soft-white sub-particles.
            let center = Point::new(px, py.min(h - 1.0));
            let base_color = if is_gold { p.gold } else { soft_white };
            let final_alpha = particle_alpha * if is_gold { 0.85 } else { 0.65 };
            let color = Color {
                a: final_alpha,
                ..base_color
            };

            if is_gold && size >= 3.0 {
                let r = size;
                let cross = canvas::Path::new(|b| {
                    b.move_to(Point::new(center.x - r, center.y));
                    b.line_to(Point::new(center.x + r, center.y));
                    b.move_to(Point::new(center.x, center.y - r));
                    b.line_to(Point::new(center.x, center.y + r));
                });
                frame.stroke(
                    &cross,
                    canvas::Stroke {
                        style: canvas::Style::Solid(color),
                        width: 1.4,
                        line_cap: canvas::LineCap::Round,
                        ..Default::default()
                    },
                );
                let dot = canvas::Path::circle(center, size * 0.4);
                frame.fill(&dot, color);
            } else {
                let dot = canvas::Path::circle(center, size * 0.6);
                frame.fill(&dot, color);
            }
        }

        vec![frame.into_geometry()]
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// BellIcon — custom canvas-drawn bell (v13.1.4b)
// ═══════════════════════════════════════════════════════════════════════════
//
// User v95+v96 reviews: the Phosphor BELL codepoint renders as a 4-bar
// hamburger glyph in our shipped TTF, not a bell. Rather than guess at the
// correct Phosphor codepoint, draw the bell ourselves via canvas Path —
// same proven pattern as ShootingStar / TabSparkle.
//
// Bell rocks gently (2.4s loop, ~±10° amplitude) when `active_count > 0`,
// stays still otherwise. Animation driven by `time` (shader_time).

pub struct BellIcon {
    pub time: f32,
    pub active_count: u32,
    pub color: Color,
}

impl canvas::Program<Message> for BellIcon {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let h = bounds.height;
        let cx = w / 2.0;
        let cy = h / 2.0;

        // Ring animation when there are active alerts. 2.4s base loop,
        // amplitude ramps up briefly within each cycle (0% → 70% still,
        // then a quick 30% rocking).
        let angle = if self.active_count > 0 {
            let phase = (self.time * std::f32::consts::TAU / 2.4) % std::f32::consts::TAU;
            // Active rocking only in last 30% of each cycle
            let active_phase =
                (phase - 0.7 * std::f32::consts::TAU).max(0.0) / (0.3 * std::f32::consts::TAU);
            if active_phase > 0.0 && active_phase < 1.0 {
                let osc = (active_phase * std::f32::consts::TAU * 3.0).sin();
                let decay = 1.0 - active_phase;
                osc * decay * 0.20 // ~±11° peak
            } else {
                0.0
            }
        } else {
            0.0
        };

        // Translate to bell center, rotate, then draw paths centered.
        // Pivot is at the top of the bell (where the handle would be).
        frame.translate(iced::Vector::new(cx, cy * 0.30));
        frame.rotate(angle);

        // Bell silhouette dimensions, scaled to fit bounds.
        // Reference 24×24 viewBox like SVG.
        let scale = (h.min(w) / 24.0) * 0.85;
        let s = |v: f32| v * scale;

        // ── Bell body — open dome with flared rim ─────────────
        // Outer outline using line_to (line-art style matching Phosphor).
        let body = canvas::Path::new(|b| {
            // Top of dome (handle attach)
            b.move_to(Point::new(s(0.0), s(-2.5)));
            // Right curve down to rim
            b.bezier_curve_to(
                Point::new(s(6.0), s(-2.5)),
                Point::new(s(6.0), s(2.5)),
                Point::new(s(7.0), s(7.0)),
            );
            // Right rim
            b.line_to(Point::new(s(8.5), s(8.5)));
            // Bottom rim left
            b.line_to(Point::new(s(-8.5), s(8.5)));
            // Left rim up
            b.line_to(Point::new(s(-7.0), s(7.0)));
            // Left curve up to dome
            b.bezier_curve_to(
                Point::new(s(-6.0), s(2.5)),
                Point::new(s(-6.0), s(-2.5)),
                Point::new(s(0.0), s(-2.5)),
            );
        });
        frame.stroke(
            &body,
            canvas::Stroke {
                style: canvas::Style::Solid(self.color),
                width: 1.6,
                line_cap: canvas::LineCap::Round,
                line_join: canvas::LineJoin::Round,
                ..canvas::Stroke::default()
            },
        );

        // ── Handle nub on top ─────────────────────────────────
        let handle = canvas::Path::new(|b| {
            b.move_to(Point::new(s(-1.5), s(-2.5)));
            b.line_to(Point::new(s(1.5), s(-2.5)));
            b.line_to(Point::new(s(1.0), s(-4.0)));
            b.line_to(Point::new(s(-1.0), s(-4.0)));
            b.close();
        });
        frame.stroke(
            &handle,
            canvas::Stroke {
                style: canvas::Style::Solid(self.color),
                width: 1.6,
                line_cap: canvas::LineCap::Round,
                line_join: canvas::LineJoin::Round,
                ..canvas::Stroke::default()
            },
        );

        // ── Clapper arc beneath rim ───────────────────────────
        let clapper = canvas::Path::new(|b| {
            b.move_to(Point::new(s(-2.0), s(9.5)));
            b.bezier_curve_to(
                Point::new(s(-1.5), s(11.0)),
                Point::new(s(1.5), s(11.0)),
                Point::new(s(2.0), s(9.5)),
            );
        });
        frame.stroke(
            &clapper,
            canvas::Stroke {
                style: canvas::Style::Solid(self.color),
                width: 1.6,
                line_cap: canvas::LineCap::Round,
                ..canvas::Stroke::default()
            },
        );

        vec![frame.into_geometry()]
    }
}
