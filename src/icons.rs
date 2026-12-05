//! Vector icons drawn with shapes, so they stay sharp at any size and need no font glyphs.

use eframe::egui::{pos2, Color32, Painter, Rect, Shape, Stroke, StrokeKind};

#[derive(Clone, Copy, PartialEq)]
pub enum Icon {
    Play,
    Pause,
    Stop,
    Prev,
    Next,
    StepBack,
    StepFwd,
    Volume(f32),
    Muted,
    Fullscreen,
    Loop,
    JumpBack,
    JumpFwd,
    Step,
}

fn tri(p: &Painter, pts: [(f32, f32); 3], r: Rect, c: Color32) {
    let at = |(x, y): (f32, f32)| pos2(r.left() + x * r.width(), r.top() + y * r.height());
    p.add(Shape::convex_polygon(pts.iter().map(|&q| at(q)).collect(), c, Stroke::NONE));
}

fn bar(p: &Painter, r: Rect, x0: f32, x1: f32, y0: f32, y1: f32, c: Color32) {
    let rr = Rect::from_min_max(
        pos2(r.left() + x0 * r.width(), r.top() + y0 * r.height()),
        pos2(r.left() + x1 * r.width(), r.top() + y1 * r.height()),
    );
    p.rect_filled(rr, 1.0, c);
}

pub fn paint(p: &Painter, r: Rect, icon: Icon, c: Color32) {
    let s = Stroke::new(r.width() * 0.09, c);
    match icon {
        Icon::Play => tri(p, [(0.25, 0.15), (0.85, 0.5), (0.25, 0.85)], r, c),
        Icon::Pause => {
            bar(p, r, 0.25, 0.42, 0.18, 0.82, c);
            bar(p, r, 0.58, 0.75, 0.18, 0.82, c);
        }
        Icon::Stop => bar(p, r, 0.24, 0.76, 0.24, 0.76, c),
        Icon::Prev => {
            bar(p, r, 0.18, 0.28, 0.22, 0.78, c);
            tri(p, [(0.8, 0.22), (0.3, 0.5), (0.8, 0.78)], r, c);
        }
        Icon::Next => {
            bar(p, r, 0.72, 0.82, 0.22, 0.78, c);
            tri(p, [(0.2, 0.22), (0.7, 0.5), (0.2, 0.78)], r, c);
        }
        Icon::StepBack => {
            tri(p, [(0.5, 0.25), (0.15, 0.5), (0.5, 0.75)], r, c);
            tri(p, [(0.85, 0.25), (0.5, 0.5), (0.85, 0.75)], r, c);
        }
        Icon::StepFwd => {
            tri(p, [(0.15, 0.25), (0.5, 0.5), (0.15, 0.75)], r, c);
            tri(p, [(0.5, 0.25), (0.85, 0.5), (0.5, 0.75)], r, c);
        }
        Icon::Volume(_) | Icon::Muted => {
            bar(p, r, 0.12, 0.3, 0.38, 0.62, c);
            tri(p, [(0.3, 0.38), (0.5, 0.18), (0.5, 0.82)], r, c);
            tri(p, [(0.3, 0.38), (0.5, 0.82), (0.3, 0.62)], r, c);
            if let Icon::Volume(level) = icon {
                let center = pos2(r.left() + 0.5 * r.width(), r.center().y);
                let waves = if level <= 0.01 { 0 } else if level < 0.5 { 1 } else { 2 };
                for i in 0..waves {
                    let rad = r.width() * (0.18 + 0.16 * i as f32);
                    let pts: Vec<_> = (-4..=4)
                        .map(|k| {
                            let a = k as f32 * 0.17;
                            pos2(center.x + rad * a.cos(), center.y + rad * a.sin())
                        })
                        .collect();
                    p.add(Shape::line(pts, s));
                }
            } else {
                let a = pos2(r.left() + 0.62 * r.width(), r.top() + 0.36 * r.height());
                let b = pos2(r.left() + 0.88 * r.width(), r.top() + 0.64 * r.height());
                p.line_segment([a, b], s);
                p.line_segment([pos2(a.x, b.y), pos2(b.x, a.y)], s);
            }
        }
        Icon::Fullscreen => {
            let (l, t, rr, b) = (r.left() + r.width() * 0.2, r.top() + r.height() * 0.2, r.right() - r.width() * 0.2, r.bottom() - r.height() * 0.2);
            let k = r.width() * 0.2;
            for (x, y, dx, dy) in [(l, t, 1.0, 1.0), (rr, t, -1.0, 1.0), (l, b, 1.0, -1.0), (rr, b, -1.0, -1.0)] {
                p.line_segment([pos2(x, y), pos2(x + dx * k, y)], s);
                p.line_segment([pos2(x, y), pos2(x, y + dy * k)], s);
            }
        }
        Icon::Step => {
            tri(p, [(0.25, 0.25), (0.6, 0.5), (0.25, 0.75)], r, c);
            bar(p, r, 0.66, 0.76, 0.25, 0.75, c);
        }
        Icon::JumpBack | Icon::JumpFwd => {
            // A circular arrow with the jump length in the middle.
            let back = icon == Icon::JumpBack;
            let (center, rad) = (r.center(), r.width() * 0.4);
            let dir = if back { -1.0 } else { 1.0 };
            let pts: Vec<_> = (0..=12)
                .map(|k| {
                    let a = -std::f32::consts::FRAC_PI_2 + dir * (0.5 + k as f32 * 0.42);
                    pos2(center.x + rad * a.cos(), center.y + rad * a.sin())
                })
                .collect();
            p.add(Shape::line(pts, Stroke::new(r.width() * 0.08, c)));
            let tip_x = center.x + dir * rad * 0.48;
            let ty = center.y - rad * 0.88;
            p.add(Shape::convex_polygon(
                vec![pos2(tip_x - dir * r.width() * 0.22, ty), pos2(tip_x, ty - r.height() * 0.16), pos2(tip_x, ty + r.height() * 0.16)],
                c,
                Stroke::NONE,
            ));
            p.text(center, eframe::egui::Align2::CENTER_CENTER, "5", eframe::egui::FontId::proportional(r.height() * 0.45), c);
        }
        Icon::Loop => {
            let inner = r.shrink2(eframe::egui::vec2(r.width() * 0.12, r.height() * 0.24));
            p.rect_stroke(inner, inner.height() * 0.4, s, StrokeKind::Middle);
            tri(p, [(0.48, 0.1), (0.68, 0.24), (0.48, 0.38)], r, c);
            tri(p, [(0.52, 0.62), (0.32, 0.76), (0.52, 0.9)], r, c);
        }
    }
}
