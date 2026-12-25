//! États et écrans de l'application.
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Align2, CentralPanel, Context, Frame, Id, Key, Label, Layout, Margin, Modal, Panel, Rect, RichText,
    ScrollArea, Sense, Shape, Ui, pos2,
    text::{LayoutJob, TextFormat},
    vec2,
};

use super::bin;
use super::plant;
use super::theme::*;
use crate::engine::family::{Family, words};
use crate::engine::{sample, scan};

const GROWTH: f32 = 1.3;
/// Au-delà, la liste de passages devient illisible et lente.
const MAX_LISTED: usize = 200;

struct Results {
    root: PathBuf,
    report: scan::Report,
    family: usize,
    copy: usize,
    layout: Option<plant::Layout>,
    since: Instant,
}

impl Results {
    fn open(&mut self, family: usize) {
        self.family = family;
        let f = self.report.families.get(family);
        self.copy = f.map_or(0, |f| {
            // On montre d'abord ce qui surprend : la copie la plus riche en texte unique.
            (0..f.docs.len()).max_by_key(|&i| (f.counts(i).0, i)).unwrap_or(0)
        });
        self.layout = f.map(plant::Layout::new);
        self.since = Instant::now();
    }
}

enum Screen {
    Home,
    Scanning { root: PathBuf, progress: Arc<scan::Progress>, rx: Receiver<Option<scan::Report>> },
    Results(Box<Results>),
}

enum Dialog {
    /// Copies à jeter, et si une perte est acceptée.
    Discard(Vec<usize>, bool),
    Unread,
}

/// Action demandée pendant le dessin, exécutée ensuite.
enum Action {
    Home,
    Pick,
    Scan(PathBuf),
    Sample,
    Cancel,
    Family(usize),
    Copy(usize),
    Open(PathBuf),
    Reveal(PathBuf),
    Ask(Dialog),
    Discard(Vec<usize>, bool),
    Harvest,
    Copied(String),
}

pub struct App {
    screen: Screen,
    dialog: Option<Dialog>,
    notice: Option<(String, Instant)>,
    animate: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, folder: Option<PathBuf>) -> Self {
        install(&cc.egui_ctx);
        let mut app = Self { screen: Screen::Home, dialog: None, notice: None, animate: animations_enabled() };
        if let Some(f) = folder {
            app.scan(f, &cc.egui_ctx);
        }
        app
    }

    fn scan(&mut self, root: PathBuf, ctx: &Context) {
        self.cancel();
        self.dialog = None;
        self.notice = None;
        let progress = Arc::new(scan::Progress::default());
        let (tx, rx) = channel();
        let (p, r, c) = (progress.clone(), root.clone(), ctx.clone());
        std::thread::spawn(move || {
            // Si la fenêtre est fermée entre-temps, plus personne n'attend le résultat.
            let _ = tx.send(scan::run(&r, &p));
            c.request_repaint();
        });
        self.screen = Screen::Scanning { root, progress, rx };
    }

    fn cancel(&self) {
        if let Screen::Scanning { progress, .. } = &self.screen {
            progress.cancel.store(true, Ordering::Relaxed);
        }
    }

    fn say(&mut self, text: impl Into<String>) {
        self.notice = Some((text.into(), Instant::now()));
    }

    fn run(&mut self, action: Action, ctx: &Context, frame: &eframe::Frame) {
        match action {
            Action::Home => self.screen = Screen::Home,
            Action::Pick => {
                if let Some(f) = rfd::FileDialog::new().set_title("Choisir un dossier").set_parent(frame).pick_folder()
                {
                    self.scan(f, ctx);
                }
            }
            Action::Scan(f) => self.scan(f, ctx),
            Action::Sample => match sample::create() {
                Ok(f) => self.scan(f, ctx),
                Err(e) => self.say(format!("L'exemple n'a pas pu être créé : {e}")),
            },
            Action::Cancel => {
                self.cancel();
                self.screen = Screen::Home;
            }
            Action::Family(i) => {
                if let Screen::Results(r) = &mut self.screen {
                    r.open(i);
                }
            }
            Action::Copy(i) => {
                if let Screen::Results(r) = &mut self.screen {
                    r.copy = i;
                }
            }
            Action::Open(p) => {
                if let Err(e) = open::that_detached(&p) {
                    self.say(format!("Le fichier n'a pas pu s'ouvrir : {e}"));
                }
            }
            Action::Reveal(p) => {
                if let Err(e) = reveal(&p) {
                    self.say(format!("Le dossier n'a pas pu s'ouvrir : {e}"));
                }
            }
            Action::Ask(d) => self.dialog = Some(d),
            Action::Discard(which, accept) => self.discard(&which, accept),
            Action::Harvest => self.harvest(frame),
            Action::Copied(t) => {
                ctx.copy_text(t);
                self.say("Passage copié");
            }
        }
    }

    fn discard(&mut self, which: &[usize], accept: bool) {
        self.dialog = None;
        let Screen::Results(r) = &mut self.screen else { return };
        let at = r.family;
        let (gone, err) = r.report.families[at].discard(which, accept, |p| bin::send(p));
        if !gone.is_empty() {
            let f = r.report.families.remove(at);
            let name = f.name.clone();
            match f.without(&gone) {
                Some(f) => {
                    r.report.families.insert(at, f);
                    r.open(at);
                }
                None => r.open(at.min(r.report.families.len().saturating_sub(1))),
            }
            self.say(format!("{} de « {name} » à la corbeille", plural(gone.len(), "copie", "copies")));
        }
        if let Some(e) = err {
            self.say(e.to_string());
        }
    }

    fn harvest(&mut self, frame: &eframe::Frame) {
        let Screen::Results(r) = &self.screen else { return };
        let f = &r.report.families[r.family];
        let Some(text) = f.harvest() else {
            self.say("La copie la plus récente contient déjà tout");
            return;
        };
        let target = rfd::FileDialog::new()
            .set_title("Enregistrer les passages absents")
            .set_file_name(format!("{}, passages absents.txt", f.name))
            .add_filter("Texte", &["txt"])
            .set_parent(frame)
            .save_file();
        let Some(path) = target else { return };
        if r.report.families.iter().flat_map(|f| &f.docs).any(|d| d.path == path) {
            self.say("Ce fichier est une des copies analysées. Choisissez un autre nom.");
            return;
        }
        // La marque d'ordre permet aux anciens éditeurs de reconnaître l'UTF-8.
        match std::fs::write(&path, format!("\u{feff}{text}")) {
            Ok(()) => {
                self.say("Passages enregistrés");
                // L'ouverture n'est qu'un confort : le fichier est déjà enregistré.
                let _ = open::that_detached(&path);
            }
            Err(e) => self.say(format!("Le fichier n'a pas pu être enregistré : {e}")),
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let mut done = None;
        if let Screen::Scanning { root, rx, .. } = &self.screen {
            match rx.try_recv() {
                Ok(Some(report)) => done = Some((root.clone(), Some(report))),
                Ok(None) => {}
                Err(std::sync::mpsc::TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(60)),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => done = Some((root.clone(), None)),
            }
        }
        match done {
            Some((root, Some(report))) => {
                let mut r = Results { root, report, family: 0, copy: 0, layout: None, since: Instant::now() };
                r.open(0);
                self.screen = Screen::Results(Box::new(r));
            }
            Some((_, None)) => {
                self.screen = Screen::Home;
                self.say("L'analyse s'est interrompue. Essayez avec un dossier plus petit.");
            }
            None => {}
        }

        let mut act = None;
        if let Some(p) = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_owned())) {
            let folder = if p.is_dir() { Some(p) } else { p.parent().map(Path::to_owned) };
            act = folder.map(Action::Scan);
        }
        match &self.screen {
            Screen::Home => home(ui, &mut act),
            Screen::Scanning { root, progress, .. } => scanning(ui, root, progress, &mut act),
            Screen::Results(r) => results(ui, r, self.animate, self.dialog.is_none(), &mut act),
        }
        if let (Some(d), Screen::Results(r)) = (&self.dialog, &self.screen) {
            let mut close = false;
            dialog(&ctx, d, r, &mut act, &mut close);
            if close {
                self.dialog = None;
            }
        }
        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::unique("depot")));
            let r = ctx.content_rect();
            p.rect_filled(r, 0.0, GLASS.gamma_multiply(0.92));
            p.text(r.center(), Align2::CENTER_CENTER, "Déposez le dossier à analyser", title(34.0), NIGHT);
        }
        self.show_notice(&ctx);
        if let Some(a) = act {
            self.run(a, &ctx, frame);
            ctx.request_repaint();
        }
    }
}

impl App {
    fn show_notice(&mut self, ctx: &Context) {
        let Some((text, at)) = &self.notice else { return };
        let life = Duration::from_secs(4) + Duration::from_millis(45 * text.chars().count() as u64);
        if at.elapsed() > life {
            self.notice = None;
            return;
        }
        egui::Area::new(Id::unique("avis"))
            .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -26.0))
            .order(egui::Order::Tooltip)
            .show(ctx, |ui| {
                Frame::new().fill(NIGHT).corner_radius(12.0).inner_margin(Margin::symmetric(18, 11)).show(ui, |ui| {
                    ui.set_max_width(560.0);
                    ui.label(RichText::new(text).font(bold(15.0)).color(FROST));
                });
            });
        ctx.request_repaint_after(Duration::from_millis(250));
    }
}

fn home(ui: &mut Ui, act: &mut Option<Action>) {
    CentralPanel::default().frame(Frame::new().fill(GLASS)).show(ui, |ui| {
        let area = ui.max_rect();
        let split = area.left() + area.width() * 0.55;
        still_life(ui, Rect::from_min_max(pos2(split, area.top()), area.max));
        let h = 430.0;
        let column = Rect::from_min_size(
            pos2(area.left() + (area.width() * 0.09).max(48.0), area.center().y - h * 0.5),
            vec2(split - area.left() - (area.width() * 0.09).max(48.0) - 10.0, h),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(column), |ui| {
            ui.label(RichText::new("Bouture").font(title(21.0)).color(LEAF_DARK));
            ui.add_space(14.0);
            ui.add(Label::new(
                RichText::new("Dix copies du même document. Laquelle peut partir\u{a0}?").font(title(39.0)).color(NIGHT).line_height(Some(45.0)),
            ));
            ui.add_space(8.0);
            ui.add(Label::new(
                RichText::new(
                    "Choisissez un dossier. Bouture retrouve les copies d'un même texte, dessine laquelle vient de laquelle, et montre ce que chacune est seule à contenir.",
                )
                .font(body(17.0))
                .color(SLATE)
                .line_height(Some(25.0)),
            ));
            ui.add_space(18.0);
            ui.horizontal_wrapped(|ui| {
                if primary(ui, "Choisir un dossier").clicked() {
                    *act = Some(Action::Pick);
                }
                if secondary(ui, "Essayer avec un exemple").clicked() {
                    *act = Some(Action::Sample);
                }
            });
            ui.add_space(14.0);
            ui.horizontal_wrapped(|ui| {
                let known = [("Documents", dirs::document_dir()), ("Bureau", dirs::desktop_dir()), ("Téléchargements", dirs::download_dir())];
                let known: Vec<_> = known.into_iter().filter_map(|(n, d)| Some((n, d.filter(|d| d.is_dir())?))).collect();
                if !known.is_empty() {
                    ui.label(RichText::new("Ou directement").color(SLATE));
                }
                for (name, d) in known {
                    if ui.link(RichText::new(name).font(bold(15.0)).underline()).clicked()
                    {
                        *act = Some(Action::Scan(d));
                    }
                }
            });
            ui.add_space(12.0);
            ui.label(RichText::new("Tout se passe sur cet ordinateur. Aucun fichier n'est modifié sans votre accord.").font(body(14.0)).color(SLATE));
        });
    });
}

/// Trois plantes sur une étagère, à l'accueil.
fn still_life(ui: &Ui, r: Rect) {
    let p = ui.painter();
    let shelf = r.top() + r.height() * 0.78;
    let s = (r.width() / 520.0).min(r.height() / 720.0);
    for (dx, h, blooms) in [(-150.0, 250.0, false), (10.0, 420.0, true), (160.0, 180.0, false)] {
        let base = pos2(r.center().x + dx * s, shelf);
        let top = base - vec2(0.0, 74.0 * s);
        let w = 40.0 * s;
        let tip = top - vec2(0.0, (h - 74.0) * s);
        p.line_segment([top, tip], egui::Stroke::new(7.0 * s, LEAF));
        let steps = (h / 90.0) as usize;
        for k in 0..steps {
            let y = top.y - (28.0 + k as f32 * 78.0) * s;
            plant::leaves(p, pos2(base.x, y), s * 1.9);
        }
        if blooms {
            plant::flower(p, tip, s * 2.7, 6);
        } else {
            plant::bud(p, tip, s * 1.7);
        }
        p.add(Shape::convex_polygon(
            vec![
                top + vec2(-w, 10.0 * s),
                top + vec2(w, 10.0 * s),
                base + vec2(w * 0.7, 0.0),
                base + vec2(-w * 0.7, 0.0),
            ],
            CLAY,
            egui::Stroke::NONE,
        ));
        p.rect_filled(
            Rect::from_min_max(top - vec2(w + 6.0 * s, 0.0), top + vec2(w + 6.0 * s, 17.0 * s)),
            5.0 * s,
            CLAY_DARK,
        );
    }
    p.rect_filled(Rect::from_min_max(pos2(r.left() + 20.0, shelf), pos2(r.right(), shelf + 10.0)), 3.0, FROST);
}

fn scanning(ui: &mut Ui, root: &Path, progress: &scan::Progress, act: &mut Option<Action>) {
    CentralPanel::default().frame(Frame::new().fill(GLASS)).show(ui, |ui| {
        let (found, read) = (progress.found.load(Ordering::Relaxed), progress.read.load(Ordering::Relaxed));
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.28);
            let (r, _) = ui.allocate_exact_size(vec2(100.0, 100.0), Sense::hover());
            plant::sprig(ui.painter(), r, read > 0);
            ui.add_space(10.0);
            ui.label(RichText::new("Lecture des documents").font(title(28.0)).color(NIGHT));
            ui.label(RichText::new(root.display().to_string()).color(SLATE));
            ui.add_space(8.0);
            let part = if read == 0 || found == 0 { 0.0 } else { read as f32 / found as f32 };
            let (bar, _) = ui.allocate_exact_size(vec2(320.0, 8.0), Sense::hover());
            ui.painter().rect_filled(bar, 4.0, MIST);
            ui.painter().rect_filled(Rect::from_min_size(bar.min, vec2(bar.width() * part, 8.0)), 4.0, LEAF);
            ui.label(
                RichText::new(if read == 0 {
                    format!("{} jusqu'ici", plural(found, "document trouvé", "documents trouvés"))
                } else {
                    format!("{read} sur {found}")
                })
                .color(SLATE),
            );
            ui.add_space(8.0);
            if secondary(ui, "Annuler").clicked() {
                *act = Some(Action::Cancel);
            }
        });
    });
}

fn results(ui: &mut Ui, r: &Results, animate: bool, keys: bool, act: &mut Option<Action>) {
    Panel::top("barre")
        .frame(Frame::new().fill(GLASS).inner_margin(Margin::symmetric(22, 12)))
        .show_separator_line(false)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let brand = ui
                    .add(Label::new(RichText::new("Bouture").font(title(21.0)).color(LEAF_DARK)).sense(Sense::click()));
                if brand.on_hover_text("Revenir à l'accueil").on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                {
                    *act = Some(Action::Home);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary(ui, "Changer de dossier").clicked() {
                        *act = Some(Action::Pick);
                    }
                    if secondary(ui, "Relancer l'analyse").clicked() {
                        *act = Some(Action::Scan(r.root.clone()));
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.add_space(10.0);
                        ui.add(Label::new(RichText::new(r.root.display().to_string()).color(SLATE)).truncate());
                    });
                });
            });
        });
    let Some(f) = r.report.families.get(r.family) else {
        nothing(ui, r, act);
        return;
    };
    Panel::left("familles")
        .exact_size(256.0)
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::new().fill(GLASS).inner_margin(Margin { left: 14, right: 6, top: 4, bottom: 14 }))
        .show(ui, |ui| families(ui, r, act));
    Panel::right("copie")
        .exact_size(348.0)
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::new().fill(FROST).inner_margin(Margin { left: 22, right: 14, top: 20, bottom: 14 }))
        .show(ui, |ui| copy(ui, f, r.copy, act));
    CentralPanel::default().frame(Frame::new().fill(GLASS)).show(ui, |ui| family(ui, r, f, animate, act));

    if keys && act.is_none() {
        let step = ui.input(|i| i32::from(i.key_pressed(Key::ArrowUp)) - i32::from(i.key_pressed(Key::ArrowDown)));
        let next = (r.copy as i32 + step).clamp(0, f.latest() as i32) as usize;
        if next != r.copy {
            *act = Some(Action::Copy(next));
        }
    }
}

fn nothing(ui: &mut Ui, r: &Results, act: &mut Option<Action>) {
    CentralPanel::default().frame(Frame::new().fill(GLASS)).show(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.3);
            let (rect, _) = ui.allocate_exact_size(vec2(90.0, 90.0), Sense::hover());
            plant::sprig(ui.painter(), rect, false);
            ui.add_space(10.0);
            ui.label(RichText::new("Aucune copie dans ce dossier").font(title(28.0)).color(NIGHT));
            ui.label(
                RichText::new(format!(
                    "{} et aucun ne ressemble à un autre.",
                    plural(r.report.read, "document lu", "documents lus")
                ))
                .color(SLATE),
            );
            ui.add_space(8.0);
            if primary(ui, "Choisir un autre dossier").clicked() {
                *act = Some(Action::Pick);
            }
            unread_link(ui, r, act);
        });
    });
}

fn unread_link(ui: &mut Ui, r: &Results, act: &mut Option<Action>) {
    let n = r.report.unread.len();
    if n > 0
        && ui
            .link(RichText::new(plural(n, "fichier non lu", "fichiers non lus")).font(body(14.0)).underline())
            .clicked()
    {
        *act = Some(Action::Ask(Dialog::Unread));
    }
}

fn families(ui: &mut Ui, r: &Results, act: &mut Option<Action>) {
    Panel::bottom("bilan").show_separator_line(false).frame(Frame::new().inner_margin(Margin::symmetric(8, 6))).show(
        ui,
        |ui| {
            ui.label(
                RichText::new(plural(r.report.read, "document lu", "documents lus")).font(body(14.0)).color(SLATE),
            );
            if r.report.truncated {
                ui.label(
                    RichText::new("Dossier très grand : seuls les 20 000 premiers documents ont été lus.")
                        .font(body(13.0))
                        .color(SLATE),
                );
            }
            unread_link(ui, r, act);
        },
    );
    ScrollArea::vertical().auto_shrink(false).show_rows(ui, 58.0, r.report.families.len(), |ui, range| {
        for i in range {
            let f = &r.report.families[i];
            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width() - 6.0, 58.0), Sense::click());
            let on = i == r.family;
            if on || resp.hovered() || resp.has_focus() {
                ui.painter().rect_filled(rect, 12.0, if on { FROST } else { FROST.gamma_multiply(0.5) });
            }
            let blooms = (0..f.latest()).any(|c| f.counts(c).0 > 0);
            plant::sprig(ui.painter(), Rect::from_min_size(rect.min + vec2(8.0, 8.0), vec2(40.0, 42.0)), blooms);
            let room = rect.width() - 64.0;
            let name = plant::one_line(ui.painter(), &f.name, bold(15.0), NIGHT, room);
            let count =
                plant::one_line(ui.painter(), &plural(f.docs.len(), "copie", "copies"), body(13.5), SLATE, room);
            ui.painter().galley(rect.min + vec2(56.0, 10.0), name, NIGHT);
            ui.painter().galley(rect.min + vec2(56.0, 31.0), count, SLATE);
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &f.name));
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !on {
                *act = Some(Action::Family(i));
            }
        }
    });
}

fn family(ui: &mut Ui, r: &Results, f: &Family, animate: bool, act: &mut Option<Action>) {
    let extra = f.superfluous();
    Panel::top("titre")
        .show_separator_line(false)
        .frame(Frame::new().inner_margin(Margin { left: 26, right: 20, top: 10, bottom: 8 }))
        .show(ui, |ui| {
            ui.add(Label::new(RichText::new(&f.name).font(title(32.0)).color(NIGHT)).truncate());
            let line = match extra.len() {
                0 => format!(
                    "{}. Chacune contient quelque chose que les autres n'ont pas.",
                    plural(f.docs.len(), "copie", "copies")
                ),
                1 => format!("{}. Une peut partir sans rien perdre.", plural(f.docs.len(), "copie", "copies")),
                n => format!("{}. {n} peuvent partir sans rien perdre.", plural(f.docs.len(), "copie", "copies")),
            };
            ui.label(RichText::new(line).font(body(16.0)).color(SLATE));
            ui.add_space(2.0);
            ui.horizontal_wrapped(|ui| {
                if !extra.is_empty()
                    && primary(ui, format!("Trier {}", plural(extra.len(), "copie", "copies"))).clicked()
                {
                    *act = Some(Action::Ask(Dialog::Discard(extra.clone(), false)));
                }
                let has_bloom = (0..f.latest()).any(|i| f.counts(i).0 > 0);
                if has_bloom
                    && secondary(ui, "Rassembler les passages absents")
                        .on_hover_text(
                            "Enregistre dans un fichier texte tout ce que la copie la plus récente ne contient pas.",
                        )
                        .clicked()
                {
                    *act = Some(Action::Harvest);
                }
            });
        });
    Panel::bottom("legende")
        .show_separator_line(false)
        .frame(Frame::new().inner_margin(Margin { left: 24, right: 10, top: 4, bottom: 10 }))
        .show(ui, |ui| {
            ui.horizontal_wrapped(plant::legend);
        });
    let growth = if animate { (r.since.elapsed().as_secs_f32() / GROWTH).min(1.0) } else { 1.0 };
    if growth < 1.0 {
        ui.ctx().request_repaint();
    }
    let Some(layout) = &r.layout else { return };
    ScrollArea::vertical().id_salt(("plante", r.family)).auto_shrink(false).stick_to_bottom(false).show(ui, |ui| {
        if let Some((i, open)) = plant::show(ui, f, layout, r.copy, growth) {
            *act = Some(if open { Action::Open(f.docs[i].path.clone()) } else { Action::Copy(i) });
        }
    });
}

fn copy(ui: &mut Ui, f: &Family, i: usize, act: &mut Option<Action>) {
    let Some(d) = f.docs.get(i) else { return };
    let (unique, near) = f.counts(i);
    ui.add(Label::new(RichText::new(d.name()).font(title(21.0)).color(NIGHT)).wrap());
    let folder = d.path.parent().map(|p| p.display().to_string()).unwrap_or_default();
    ui.add(Label::new(RichText::new(&folder).font(body(13.5)).color(SLATE)).truncate());
    ui.label(RichText::new(format!("Modifiée le {}", date(d.date))).font(body(13.5)).color(SLATE));
    if let Some(p) = f.parent[i] {
        ui.add(
            Label::new(
                RichText::new(format!("Vient sans doute de {}", f.docs[p].name())).font(body(13.5)).color(SLATE),
            )
            .wrap(),
        );
    }
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        if secondary(ui, "Ouvrir").clicked() {
            *act = Some(Action::Open(d.path.clone()));
        }
        if secondary(ui, "Montrer").on_hover_text("Montrer dans son dossier").clicked() {
            *act = Some(Action::Reveal(d.path.clone()));
        }
        if secondary(ui, "Jeter").on_hover_text("Mettre cette copie à la corbeille").clicked() {
            *act = Some(Action::Ask(Dialog::Discard(vec![i], unique + near > 0)));
        }
    });
    ui.add_space(10.0);
    if unique + near == 0 {
        ui.label(RichText::new("Rien à perdre").font(title(18.0)).color(LEAF_DARK));
        ui.add(
            Label::new(
                RichText::new(
                    "Tout le texte et toutes les images de cette copie existent aussi dans au moins une autre.",
                )
                .color(SLATE),
            )
            .wrap(),
        );
        return;
    }
    ScrollArea::vertical().id_salt(("passages", f.docs.len(), i)).auto_shrink(false).show(ui, |ui| {
        ui.set_width(ui.available_width() - 10.0);
        if unique > 0 {
            ui.label(
                RichText::new(format!(
                    "{} dans aucune autre copie",
                    plural(unique, "passage présent", "passages présents")
                ))
                .font(bold(15.5))
                .color(PETAL_DARK),
            );
            for l in f.losses[i].iter().filter(|l| l.near.is_none()).take(MAX_LISTED) {
                let text = &d.passages[l.passage].text;
                if passage(ui, marked(text, |_| true)).clicked() {
                    *act = Some(Action::Copied(text.clone()));
                }
            }
            more(ui, unique);
            ui.add_space(10.0);
        }
        if near > 0 {
            ui.label(
                RichText::new(format!("{} autrement ailleurs", plural(near, "phrase tournée", "phrases tournées")))
                    .font(bold(15.5))
                    .color(NIGHT),
            );
            for (l, (j, q)) in f.losses[i].iter().filter_map(|l| l.near.map(|n| (l, n))).take(MAX_LISTED) {
                let text = &d.passages[l.passage].text;
                let other = &f.docs[j].passages[q].text;
                let known = words(other);
                if passage(ui, marked(text, |w| !words(w).iter().all(|w| known.contains(w)))).clicked() {
                    *act = Some(Action::Copied(text.clone()));
                }
                ui.add(
                    Label::new(
                        RichText::new(format!("Dans {} : {other}", f.docs[j].name())).font(body(13.5)).color(SLATE),
                    )
                    .wrap(),
                );
                ui.add_space(6.0);
            }
            more(ui, near);
        }
    });
}

fn more(ui: &mut Ui, n: usize) {
    if n > MAX_LISTED {
        ui.label(RichText::new(format!("Et {} de plus. Ouvrez la copie pour tout lire.", n - MAX_LISTED)).color(SLATE));
    }
}

fn passage(ui: &mut Ui, job: LayoutJob) -> egui::Response {
    ui.add(Label::new(job).wrap().sense(Sense::click()))
        .on_hover_text("Cliquer pour copier")
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Texte surligné au feutre rose là où `mark` le demande.
fn marked(text: &str, mark: impl Fn(&str) -> bool) -> LayoutJob {
    let mut job = LayoutJob::default();
    let mut previous = false;
    for (n, w) in text.split(' ').enumerate() {
        let on = mark(w);
        let format = |on: bool| TextFormat {
            background: if on { PETAL_WASH } else { egui::Color32::TRANSPARENT },
            line_height: Some(23.0),
            ..TextFormat::simple(body(15.0), NIGHT)
        };
        if n > 0 {
            job.append(" ", 0.0, format(on && previous));
        }
        job.append(w, 0.0, format(on));
        previous = on;
    }
    job
}

fn dialog(ctx: &Context, d: &Dialog, r: &Results, act: &mut Option<Action>, close: &mut bool) {
    let modal = Modal::new(Id::unique("dialogue"))
        .backdrop_color(NIGHT.gamma_multiply(0.35))
        .frame(Frame::new().fill(FROST).corner_radius(18.0).inner_margin(Margin::same(26)))
        .show(ctx, |ui| {
            ui.set_width(480.0);
            match d {
                Dialog::Discard(which, accept) => {
                    let Some(f) = r.report.families.get(r.family) else { return };
                    let head = if *accept { "Cette copie contient du texte unique".to_owned() } else { format!("Mettre {} à la corbeille ?", plural(which.len(), "copie", "copies")) };
                    ui.add(Label::new(RichText::new(head).font(title(24.0)).color(NIGHT)).wrap());
                    let why = if *accept {
                        let (u, n) = f.counts(which[0]);
                        let what = match (u, n) {
                            (0, n) => plural(n, "formulation", "formulations"),
                            (u, 0) => plural(u, "passage", "passages"),
                            (u, n) => format!(
                                "{} et {}",
                                plural(u, "passage", "passages"),
                                plural(n, "formulation", "formulations")
                            ),
                        };
                        let verb = if u + n < 2 { "n'existe" } else { "n'existent" };
                        format!("{what} {verb} que là. La copie restera récupérable tant que la corbeille n'est pas vidée.")
                    } else {
                        "Leur texte et leurs images existent aussi dans les copies gardées. La mise en page n'est pas comparée. Vous pourrez les restaurer depuis la corbeille.".to_owned()
                    };
                    ui.add(Label::new(RichText::new(why).color(SLATE)).wrap());
                    ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                        for &i in which {
                            ui.add(Label::new(RichText::new(f.docs[i].path.strip_prefix(&r.root).unwrap_or(&f.docs[i].path).display().to_string()).font(bold(14.5)).color(NIGHT)).wrap());
                        }
                    });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let go = if *accept { secondary(ui, "Jeter quand même") } else { primary(ui, "Mettre à la corbeille") };
                        if go.clicked() {
                            *act = Some(Action::Discard(which.clone(), *accept));
                        }
                        if secondary(ui, if *accept { "Garder" } else { "Annuler" }).clicked() {
                            *close = true;
                        }
                    });
                }
                Dialog::Unread => {
                    ui.label(RichText::new("Fichiers non lus").font(title(24.0)).color(NIGHT));
                    ui.add(Label::new(RichText::new("Ils n'entrent dans aucune comparaison et ne seront jamais proposés au tri.").color(SLATE)).wrap());
                    ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                        for (p, why) in r.report.unread.iter().take(500) {
                            ui.add(Label::new(RichText::new(p.strip_prefix(&r.root).unwrap_or(p).display().to_string()).font(bold(14.0)).color(NIGHT)).wrap());
                            ui.add(Label::new(RichText::new(why).font(body(13.5)).color(SLATE)).wrap());
                        }
                    });
                    if secondary(ui, "Fermer").clicked() {
                        *close = true;
                    }
                }
            }
        });
    *close |= modal.should_close();
}

#[cfg(windows)]
fn reveal(path: &Path) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    // explorer.exe attend les guillemets autour du seul chemin.
    std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{}\"", path.display())).spawn().map(drop)
}

#[cfg(not(windows))]
fn reveal(path: &Path) -> std::io::Result<()> {
    open::that_detached(path.parent().unwrap_or(path))
}

/// Suit le réglage « Effets d'animation » de Windows.
#[cfg(windows)]
fn animations_enabled() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW};
    let mut on: i32 = 1;
    // SAFETY: pour cette action, Windows écrit un BOOL (4 octets) à l'adresse donnée, valide ici.
    let ok = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut on).cast(), 0) };
    ok == 0 || on != 0
}

#[cfg(not(windows))]
fn animations_enabled() -> bool {
    true
}
