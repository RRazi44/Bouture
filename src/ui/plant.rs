//! Dessin d'une famille : la plus ancienne copie sort du pot, le temps monte.
use std::sync::Arc;

use eframe::egui::{
    self, Align2, Color32, CursorIcon, Galley, Painter, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2, pos2,
    text::{LayoutJob, TextFormat, TextWrapping},
    vec2,
};
use eframe::epaint::CubicBezierShape;

use super::theme::*;
use crate::engine::family::Family;

const ROW_MIN: f32 = 56.0;
const ROW_MAX: f32 = 72.0;
const LANE: f32 = 58.0;
const POT: f32 = 92.0;

/// Voie de chaque copie : 0 pour la tige, négatif à gauche, positif à droite.
pub struct Layout {
    lanes: Vec<i32>,
    /// Rangs occupés par chaque rameau : (voie, début, fin).
    spans: Vec<(i32, usize, usize)>,
}

impl Layout {
    pub fn new(f: &Family) -> Self {
        let n = f.docs.len();
        let mut lanes: Vec<Option<i32>> = vec![None; n];
        let mut at = Some(f.latest());
        while let Some(i) = at {
            lanes[i] = Some(0);
            at = f.parent[i];
        }
        let mut spans: Vec<(i32, usize, usize)> = Vec::new();
        let mut side = 1;
        for start in 0..n {
            if lanes[start].is_some() {
                continue;
            }
            let mut chain = vec![start];
            while let Some(next) = (0..n).find(|&j| lanes[j].is_none() && f.parent[j] == chain.last().copied()) {
                chain.push(next);
            }
            let from = f.parent[start].unwrap_or(start);
            let to = chain.last().copied().unwrap_or(start);
            // Un rameau issu d'une branche reste du même côté qu'elle.
            let origin = lanes[from].unwrap_or(0);
            let sign = if origin == 0 { side } else { origin.signum() };
            let free = |l: i32| !spans.iter().any(|s| s.0 == l && s.1 <= to && from <= s.2);
            let lane = (origin.abs() + 1..).map(|k| k * sign).find(|&l| free(l)).unwrap_or(sign);
            for i in chain {
                lanes[i] = Some(lane);
            }
            spans.push((lane, from, to));
            if origin == 0 {
                side = -side;
            }
        }
        Self { lanes: lanes.into_iter().map(|l| l.unwrap_or(0)).collect(), spans }
    }

    /// Voie la plus éloignée occupée à ce rang, d'un côté donné.
    fn reach(&self, rank: usize, sign: i32) -> i32 {
        self.spans
            .iter()
            .filter(|s| s.0.signum() == sign && s.1 <= rank && rank <= s.2)
            .map(|s| s.0.abs())
            .max()
            .unwrap_or(0)
    }
}

/// Dessine la plante et renvoie la copie cliquée. `growth` va de 0 à 1.
pub fn show(ui: &mut Ui, f: &Family, layout: &Layout, selected: usize, growth: f32) -> Option<(usize, bool)> {
    // Les rangs se resserrent un peu pour que la plante tienne à l'écran, puis la vue défile.
    let margins = POT + 40.0;
    let copies = f.docs.len() as f32;
    let row = ((ui.available_height() - margins) / copies).clamp(ROW_MIN, ROW_MAX);
    let size = vec2(ui.available_width(), (copies * row + margins).max(ui.available_height()));
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter().clone();
    let cx = area.center().x;
    // Les plantes larges resserrent leurs rameaux plutôt que de sortir du cadre.
    let widest = layout.lanes.iter().map(|l| l.abs()).max().unwrap_or(0).max(1) as f32;
    let lane_w = LANE.min((area.width() * 0.5 - 215.0).max(60.0) / widest);
    let soil = area.bottom() - POT;
    let at = |i: usize| {
        let sway = (i as f32 * 1.7).sin() * 5.0;
        pos2(cx + layout.lanes[i] as f32 * lane_w + sway, soil - 34.0 - i as f32 * row)
    };
    let n = f.docs.len();
    let progress = |rank: usize| (growth * (n as f32 + 1.0) - rank as f32).clamp(0.0, 1.0);

    let stem = |color, w: f32| Stroke::new(w, color);
    p.line_segment([pos2(cx, soil + 6.0), at(0)], stem(LEAF, 6.0));
    for i in 0..n {
        let Some(parent) = f.parent[i] else { continue };
        let (a, b) = (at(parent), at(i));
        let t = progress(i);
        if t <= 0.0 {
            continue;
        }
        let trunk = layout.lanes[i] == 0;
        let bend = pos2(b.x, a.y - row);
        let curve = CubicBezierShape::from_points_stroke(
            [a, a + vec2(0.0, -row * 0.55), bend + vec2(0.0, row * 0.5), bend],
            false,
            Color32::TRANSPARENT,
            Stroke::NONE,
        );
        let mut pts: Vec<Pos2> = (0..=16).map(|k| curve.sample(k as f32 / 16.0)).collect();
        if bend.y - b.y > 1.0 {
            pts.push(b);
        }
        let shown = partial(&pts, t);
        p.line(
            shown,
            stem(if trunk { LEAF } else { LEAF_PALE.lerp_to_gamma(LEAF, 0.45) }, if trunk { 6.0 } else { 4.0 }),
        );
    }
    pot(&p, pos2(cx, soil));

    let mut clicked = None;
    for i in 0..n {
        let t = progress(i);
        if t < 0.35 {
            continue;
        }
        let scale = ease((t - 0.35) / 0.65);
        let c = at(i);
        let (unique, reworded) = f.counts(i);
        let latest = i == f.latest();

        // L'étiquette se place au-delà des rameaux présents à ce rang.
        let lane = layout.lanes[i];
        let (left, right) = (layout.reach(i, -1), layout.reach(i, 1));
        let sign = if lane != 0 {
            lane.signum()
        } else if right < left || (right == left && i % 2 == 0) {
            1
        } else {
            -1
        };
        let reach = if sign > 0 { right } else { left }.max(lane.abs());
        let x = cx + sign as f32 * (reach as f32 * lane_w + 40.0);
        let room = if sign > 0 { area.right() - x - 14.0 } else { x - area.left() - 14.0 };

        let name = file_name(&p, &f.docs[i].name(), bold(14.5), room);
        let (note, color) = match (unique, reworded) {
            (0, 0) => ("rien à perdre".to_owned(), SLATE),
            (0, r) => (format!("{} autrement", plural(r, "phrase tournée", "phrases tournées")), SLATE),
            (u, _) => (plural(u, "passage unique", "passages uniques"), PETAL_DARK),
        };
        let when = one_line(&p, &format!("{}, {note}", date(f.docs[i].date)), body(13.0), color, room);
        let tag = latest.then(|| one_line(&p, "La plus récente", bold(12.5), NIGHT, room));
        let w = name.size().x.max(when.size().x).max(tag.as_ref().map_or(0.0, |g| g.size().x + 14.0));
        let label = Rect::from_min_size(pos2(if sign > 0 { x } else { x - w }, c.y - 19.0), vec2(w, 38.0));

        let hit = label.expand2(vec2(8.0, 6.0)).union(Rect::from_center_size(c, Vec2::splat(44.0)));
        let r = ui
            .interact(hit, ui.scope_id().with(("copie", i)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(f.docs[i].path.display().to_string());
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, f.docs[i].name()));
        if r.clicked() {
            clicked = Some((i, false));
        }
        if r.double_clicked() {
            clicked = Some((i, true));
        }
        let strong = i == selected;
        if strong || r.hovered() || r.has_focus() {
            let fill = if strong { FROST } else { FROST.gamma_multiply(0.6) };
            p.rect_filled(label.expand2(vec2(10.0, 6.0)), 10.0, fill);
        }
        if reach > lane.abs() {
            let edge = if sign > 0 { label.left() - 12.0 } else { label.right() + 12.0 };
            p.extend(Shape::dashed_line(
                &[pos2(c.x + sign as f32 * 24.0, c.y), pos2(edge, c.y)],
                Stroke::new(1.0, LEAF_PALE),
                3.0,
                4.0,
            ));
        }
        if latest {
            p.circle_filled(c, 28.0 * scale, POLLEN_WASH);
        }
        match (unique, reworded) {
            (0, 0) => leaves(&p, c, scale),
            (0, _) => bud(&p, c, scale),
            (u, _) => flower(&p, c, scale * (0.82 + (u as f32).sqrt().min(4.0) * 0.09), 5 + (u / 3).min(4)),
        }
        if strong {
            p.circle_stroke(c, 28.0 * scale, Stroke::new(2.0, NIGHT));
        }
        let fade = scale.clamp(0.0, 1.0);
        let put = |g: Arc<Galley>, y: f32| {
            let gx = if sign > 0 { label.left() } else { label.right() - g.size().x };
            p.galley_with_opacity(pos2(gx, y), g, fade);
        };
        put(name, label.top() + 1.0);
        put(when, label.top() + 20.0);
        if let Some(g) = tag {
            let gx = if sign > 0 { label.left() } else { label.right() - g.size().x - 14.0 };
            let chip = Rect::from_min_size(pos2(gx, label.top() - 24.0), g.size() + vec2(14.0, 4.0));
            p.rect_filled(chip, 6.0, POLLEN.gamma_multiply(fade));
            p.galley_with_opacity(chip.min + vec2(7.0, 2.0), g, fade);
        }
    }
    clicked
}

trait Fade {
    fn galley_with_opacity(&self, pos: Pos2, g: Arc<Galley>, opacity: f32);
}

impl Fade for Painter {
    fn galley_with_opacity(&self, pos: Pos2, g: Arc<Galley>, opacity: f32) {
        self.add(eframe::epaint::TextShape::new(pos, g, NIGHT).with_opacity_factor(opacity));
    }
}

fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

fn partial(pts: &[Pos2], t: f32) -> Vec<Pos2> {
    let total: f32 = pts.windows(2).map(|w| w[0].distance(w[1])).sum();
    let mut left = total * t;
    let mut out = vec![pts[0]];
    for w in pts.windows(2) {
        let d = w[0].distance(w[1]);
        if d >= left {
            out.push(w[0] + (w[1] - w[0]) * (left / d.max(0.01)));
            break;
        }
        left -= d;
        out.push(w[1]);
    }
    out
}

pub fn one_line(p: &Painter, text: &str, font: egui::FontId, color: Color32, width: f32) -> Arc<Galley> {
    let mut job = LayoutJob::single_section(text.to_owned(), TextFormat::simple(font, color));
    job.wrap = TextWrapping::truncate_at_width(width.max(40.0));
    p.layout_job(job)
}

/// Les copies d'une famille diffèrent surtout par la fin de leur nom : on abrège au milieu.
fn file_name(p: &Painter, name: &str, font: egui::FontId, room: f32) -> Arc<Galley> {
    let full = p.layout_no_wrap(name.to_owned(), font.clone(), NIGHT);
    if full.size().x <= room {
        return full;
    }
    let chars: Vec<char> = name.chars().collect();
    let mut keep = (chars.len() as f32 * room / full.size().x) as usize;
    while keep > 10 {
        let head = keep / 3;
        let text: String = chars[..head].iter().chain(&['…']).chain(&chars[chars.len() - (keep - head)..]).collect();
        let g = p.layout_no_wrap(text, font.clone(), NIGHT);
        if g.size().x <= room {
            return g;
        }
        keep -= 1;
    }
    one_line(p, name, font, NIGHT, room)
}

/// Forme en amande, partant de `base` dans la direction `dir`.
fn blade(base: Pos2, dir: Vec2, width: f32, color: Color32) -> Shape {
    let side = dir.rot90() * width;
    let tip = base + dir;
    let edge = |s: f32| {
        (0..=10).map(move |k| {
            let t = k as f32 / 10.0;
            base + (tip - base) * t + side * s * (t * std::f32::consts::PI).sin()
        })
    };
    let pts: Vec<Pos2> = edge(1.0).chain(edge(-1.0).rev().skip(1).take(9)).collect();
    Shape::convex_polygon(pts, color, Stroke::NONE)
}

pub fn leaves(p: &Painter, c: Pos2, s: f32) {
    p.add(blade(c + vec2(0.0, 5.0 * s), vec2(-24.0, -13.0) * s, 0.27, LEAF));
    p.add(blade(c + vec2(0.0, 5.0 * s), vec2(24.0, -13.0) * s, 0.27, LEAF));
}

pub fn bud(p: &Painter, c: Pos2, s: f32) {
    p.add(blade(c + vec2(0.0, 10.0 * s), vec2(0.0, -30.0) * s, 0.3, PETAL));
    p.add(blade(c + vec2(0.0, 13.0 * s), vec2(-9.0, -20.0) * s, 0.24, LEAF));
    p.add(blade(c + vec2(0.0, 13.0 * s), vec2(9.0, -20.0) * s, 0.24, LEAF));
}

pub fn flower(p: &Painter, c: Pos2, s: f32, petals: usize) {
    for k in 0..petals {
        let a = std::f32::consts::TAU * k as f32 / petals as f32 - std::f32::consts::FRAC_PI_2;
        let d = Vec2::angled(a);
        let pts = (0..20)
            .map(|j| {
                let b = std::f32::consts::TAU * j as f32 / 20.0;
                c + (d * (12.5 + 9.5 * b.cos()) + d.rot90() * (6.8 * b.sin())) * s
            })
            .collect();
        p.add(Shape::convex_polygon(pts, PETAL, Stroke::NONE));
    }
    p.circle_filled(c, 5.8 * s, POLLEN);
}

fn pot(p: &Painter, top: Pos2) {
    let (w, h) = (46.0, 60.0);
    p.add(egui::epaint::EllipseShape::filled(top + vec2(0.0, h + 8.0), vec2(74.0, 7.0), MIST));
    p.add(Shape::convex_polygon(
        vec![top + vec2(-w, 10.0), top + vec2(w, 10.0), top + vec2(w * 0.68, h + 8.0), top + vec2(-w * 0.68, h + 8.0)],
        CLAY,
        Stroke::NONE,
    ));
    p.rect_filled(Rect::from_min_max(top + vec2(-w - 7.0, 0.0), top + vec2(w + 7.0, 17.0)), 5.0, CLAY_DARK);
}

/// Petite plante de la liste et de l'accueil.
pub fn sprig(p: &Painter, rect: Rect, blooms: bool) {
    let c = rect.center();
    let s = rect.height() / 60.0;
    p.line_segment([pos2(c.x, rect.bottom() - 2.0 * s), pos2(c.x, c.y - 6.0 * s)], Stroke::new(4.0 * s, LEAF));
    leaves(p, c + vec2(0.0, 14.0 * s), s * 0.9);
    if blooms {
        flower(p, c - vec2(0.0, 9.0 * s), s * 0.85, 5);
    } else {
        p.add(blade(c, vec2(0.0, -24.0) * s, 0.27, LEAF));
    }
}

/// Légende : ce que veut dire chaque forme.
pub fn legend(ui: &mut Ui) {
    type Glyph = fn(&Painter, Pos2, f32);
    let items: [(Glyph, &str); 3] = [
        (|p, c, s| flower(p, c, s, 5), "contient du texte introuvable ailleurs"),
        (bud, "dit la même chose autrement"),
        (leaves, "rien à perdre"),
    ];
    for (draw, text) in items {
        let g = one_line(ui.painter(), text, body(13.0), SLATE, 400.0);
        let (r, _) = ui.allocate_exact_size(vec2(26.0 + g.size().x + 10.0, 24.0), Sense::hover());
        draw(ui.painter(), pos2(r.left() + 11.0, r.center().y), 0.5);
        let at = Align2::LEFT_CENTER.anchor_size(pos2(r.left() + 26.0, r.center().y), g.size());
        ui.painter().galley(at.min, g, SLATE);
    }
}
