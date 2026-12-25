//! Couleurs, polices et composants de base.
use std::sync::Arc;

use eframe::egui::{
    self, Button, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Response, RichText,
    Stroke, Ui, Vec2,
};

pub const GLASS: Color32 = Color32::from_rgb(0xE4, 0xEE, 0xF3);
pub const FROST: Color32 = Color32::from_rgb(0xF9, 0xFC, 0xFD);
pub const MIST: Color32 = Color32::from_rgb(0xD3, 0xE2, 0xEA);
pub const NIGHT: Color32 = Color32::from_rgb(0x1E, 0x3B, 0x4C);
pub const SLATE: Color32 = Color32::from_rgb(0x4B, 0x66, 0x76);
pub const LEAF: Color32 = Color32::from_rgb(0x3F, 0x8F, 0x6F);
pub const LEAF_DARK: Color32 = Color32::from_rgb(0x2B, 0x73, 0x57);
pub const LEAF_PALE: Color32 = Color32::from_rgb(0x8F, 0xBF, 0xAA);
pub const PETAL: Color32 = Color32::from_rgb(0xE2, 0x7A, 0x9F);
pub const PETAL_DARK: Color32 = Color32::from_rgb(0xA3, 0x2F, 0x5C);
pub const PETAL_WASH: Color32 = Color32::from_rgb(0xFB, 0xDF, 0xE9);
pub const POLLEN: Color32 = Color32::from_rgb(0xF1, 0xBE, 0x4B);
pub const POLLEN_WASH: Color32 = Color32::from_rgb(0xFB, 0xE7, 0xB8);
pub const CLAY: Color32 = Color32::from_rgb(0xB9, 0x86, 0x6B);
pub const CLAY_DARK: Color32 = Color32::from_rgb(0x9C, 0x6C, 0x53);

pub fn title(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("titre".into()))
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("gras".into()))
}

pub fn body(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn install(ctx: &Context) {
    let mut fonts = FontDefinitions::empty();
    for (name, bytes) in [
        ("texte", include_bytes!("../../assets/fonts/Atkinson-Regular.ttf").as_slice()),
        ("gras", include_bytes!("../../assets/fonts/Atkinson-SemiBold.ttf").as_slice()),
        ("titre", include_bytes!("../../assets/fonts/Bricolage-SemiBold.ttf").as_slice()),
    ] {
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
    }
    for (family, chain) in [
        (FontFamily::Proportional, ["texte", "titre"]),
        (FontFamily::Monospace, ["texte", "titre"]),
        (FontFamily::Name("gras".into()), ["gras", "texte"]),
        (FontFamily::Name("titre".into()), ["titre", "texte"]),
    ] {
        fonts.families.insert(family, chain.iter().map(|s| (*s).to_owned()).collect());
    }
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::Theme::Light);
    ctx.all_styles_mut(|s| {
        s.text_styles = [
            (egui::TextStyle::Small, body(13.0)),
            (egui::TextStyle::Body, body(15.0)),
            (egui::TextStyle::Button, bold(15.0)),
            (egui::TextStyle::Heading, title(24.0)),
            (egui::TextStyle::Monospace, body(14.0)),
        ]
        .into();
        s.spacing.item_spacing = Vec2::new(8.0, 8.0);
        s.spacing.button_padding = Vec2::new(14.0, 8.0);
        s.spacing.scroll = egui::style::ScrollStyle::thin();
        s.interaction.selectable_labels = false;
        let v = &mut s.visuals;
        v.panel_fill = GLASS;
        v.window_fill = FROST;
        v.extreme_bg_color = FROST;
        v.window_stroke = Stroke::NONE;
        v.window_corner_radius = CornerRadius::same(18);
        v.selection.bg_fill = PETAL_WASH;
        v.selection.stroke = Stroke::new(1.5, NIGHT);
        v.hyperlink_color = LEAF_DARK;
        let w = &mut v.widgets;
        for (state, fill, stroke) in [
            (&mut w.noninteractive, FROST, Stroke::new(1.0, MIST)),
            (&mut w.inactive, FROST, Stroke::new(1.0, MIST)),
            (&mut w.hovered, Color32::WHITE, Stroke::new(1.5, LEAF)),
            (&mut w.active, MIST, Stroke::new(2.0, NIGHT)),
            (&mut w.open, FROST, Stroke::new(1.5, LEAF)),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke = stroke;
            state.fg_stroke = Stroke::new(1.5, NIGHT);
            state.corner_radius = CornerRadius::same(9);
            state.expansion = 0.0;
        }
    });
}

pub fn primary(ui: &mut Ui, text: impl Into<String>) -> Response {
    let r = ui.add(
        Button::new(RichText::new(text).font(bold(15.0)).color(Color32::WHITE))
            .fill(LEAF_DARK)
            .stroke(Stroke::new(1.0, LEAF_DARK)),
    );
    if r.hovered() || r.has_focus() {
        ui.painter().rect_stroke(r.rect.expand(2.5), 11.0, Stroke::new(1.5, LEAF_DARK), egui::StrokeKind::Middle);
    }
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn secondary(ui: &mut Ui, text: impl Into<String>) -> Response {
    ui.button(RichText::new(text).font(bold(15.0)).color(NIGHT)).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Accorde un nom avec son nombre : `plural(2, "copie", "copies")` donne « 2 copies ».
pub fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n < 2 { one } else { many })
}

pub fn date(t: std::time::SystemTime) -> String {
    use chrono::Datelike;
    const MONTHS: [&str; 12] =
        ["janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."];
    let d: chrono::DateTime<chrono::Local> = t.into();
    format!("{} {} {}", d.day(), MONTHS[d.month0() as usize], d.year())
}
