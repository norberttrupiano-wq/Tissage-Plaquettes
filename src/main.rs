#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod fiche;
mod langue;
mod modele;
mod rendu;

use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Mesh, Pos2, Rect, Sense, Stroke, StrokeKind};
use langue::Langue;
use modele::*;
use std::path::{Path, PathBuf};

const COL: f32 = 30.0; // largeur d'une carte dans les grilles
const LIG: f32 = 22.0; // hauteur d'une ligne
const MARGE: f32 = 92.0; // colonne des titres
const AVANT: Color32 = Color32::from_rgb(250, 246, 236);
const ARRIERE: Color32 = Color32::from_rgb(120, 140, 168);
const REPOS: Color32 = Color32::from_rgb(214, 208, 196);
const ACCENT: Color32 = Color32::from_rgb(190, 80, 30);
const CHOISI: Color32 = Color32::from_rgb(250, 222, 190);
const ENCRE: Color32 = Color32::from_rgb(40, 38, 36);

/// Formulaire ouvert par « Proposer une amélioration ».
const FORMULAIRE: &str = "https://docs.google.com/forms/d/e/1FAIpQLScsT7VEP1ULswwKxtBQCyEZGuUnUKNR0IM06Jsh5weiOhv6jQ/viewform";
const SITE: &str = "https://github.com/norberttrupiano-wq/Tissage-Plaquettes";

#[derive(Clone, Copy, PartialEq)]
enum Onglet { Conception, Tissage, Aide }

#[derive(Clone, Copy, PartialEq)]
enum Portee { Ensemble, Paquets, Individuel }

/// Faces montrées dans l'aperçu.
#[derive(Clone, Copy, PartialEq)]
enum Faces { Deux, Endroit, Envers }

struct App {
    langue: Langue,
    /// Dossier où la langue est mémorisée.
    reglages: Option<PathBuf>,
    motif: Motif,
    sim: Simulation,
    /// Dernier motif simulé : sert aussi à détecter les modifications.
    calcule: Motif,
    stable: Motif,
    annuler: Vec<Motif>,
    refaire: Vec<Motif>,
    onglet: Onglet,
    portee: Portee,
    /// Rotation posée par un clic ; None = choisir une ligne sans rien changer.
    outil: Option<i8>,
    faces: Faces,
    /// Panneau de droite : grille AV/AR au lieu du tableau des passages.
    grille: bool,
    /// Passage et carte sous le pointeur dans l'aperçu.
    survol: Option<(usize, usize)>,
    couleur: Option<usize>,
    rang: usize,
    passage: usize,
    zoom: f32,
    chemin: Option<PathBuf>,
    enregistre: (Motif, usize),
    message: String,
    fermer: bool,
    confirmer: Option<Action>,
    /// Fenêtre « À propos » ouverte.
    a_propos: bool,
}

#[derive(Clone)]
enum Action { Fermer, Ouvrir, Charger(Box<Motif>), Exemple(PathBuf) }

/// Dossier « exemples » : à côté du programme, plus haut (target/release), ou dossier courant.
fn dossier_exemples() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok();
    exe.iter().flat_map(|e| e.ancestors().skip(1).take(4)).map(Path::to_path_buf)
        .chain(std::env::current_dir().ok())
        .map(|d| d.join("exemples"))
        .find(|d| d.is_dir())
}

/// Motifs d'un dossier, par ordre alphabétique : nom à afficher et fichier.
fn lister_motifs(dossier: &Path) -> Vec<(String, PathBuf)> {
    let mut liste: Vec<(String, PathBuf)> = std::fs::read_dir(dossier).into_iter().flatten().flatten()
        .map(|e| e.path())
        .filter(|f| f.is_file() && f.extension().is_some_and(|x| x.eq_ignore_ascii_case("json")))
        .filter_map(|f| Some((f.file_stem()?.to_string_lossy().replace('_', " "), f)))
        .collect();
    liste.sort();
    liste
}

fn col(c: [u8; 3]) -> Color32 { Color32::from_rgb(c[0], c[1], c[2]) }

fn contraste(c: Color32) -> Color32 {
    if c.r() as u32 * 3 + c.g() as u32 * 6 + c.b() as u32 > 1300 { Color32::BLACK } else { Color32::WHITE }
}

fn trait_epais(mesh: &mut Mesh, a: Pos2, b: Pos2, ep: f32, c: Color32) {
    let d = b - a;
    if d.length_sq() < 1e-6 { return; }
    let n = d.normalized().rot90() * ep / 2.0;
    let i = mesh.vertices.len() as u32;
    for p in [a + n, b + n, b - n, a - n] { mesh.colored_vertex(p, c); }
    mesh.add_triangle(i, i + 1, i + 2);
    mesh.add_triangle(i, i + 2, i + 3);
}

/// Bouton dessiné : une carte à `n` trous. Trou central plein s'il reçoit un fil d'âme, vide sinon.
fn bouton_carte(ui: &mut egui::Ui, n: usize, ame: bool, choisi: bool, lg: Langue) -> egui::Response {
    let (rep, p) = ui.allocate_painter(vec2(50.0, 50.0), Sense::click());
    let nom = tr!(lg, "{} ({n} trous)", "{} ({n} holes)", nom_forme(n, lg));
    rep.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, choisi, &nom));
    let v = ui.visuals();
    let fond = if choisi { v.selection.bg_fill } else if rep.hovered() { v.widgets.hovered.weak_bg_fill } else { Color32::TRANSPARENT };
    p.rect_filled(rep.rect, 5.0, fond);
    // Rayon, part du rayon où sont les trous, décalage qui centre la forme dans le bouton.
    let (r, trous, bas) = match n { 3 => (24.0, 0.50, 5.5), 4 => (25.0, 0.62, 0.0), 5 => (21.5, 0.62, 1.5), _ => (21.5, 0.64, 0.0) };
    let centre = rep.rect.center() + vec2(0.0, bas);
    let pointe = if n == 4 { 45.0 } else { 90.0f32 };
    let sommet = |k: usize, r: f32| { let a = (pointe + k as f32 * 360.0 / n as f32).to_radians(); centre + vec2(a.cos(), -a.sin()) * r };
    p.add(egui::Shape::convex_polygon((0..n).rev().map(|k| sommet(k, r)).collect(), Color32::WHITE, Stroke::new(2.5_f32, ENCRE)));
    for k in 0..n { p.circle_filled(sommet(k, r * trous), 3.0, ENCRE); }
    if ame { p.circle_filled(centre, 3.0, ENCRE); } else { p.circle_stroke(centre, 2.5, Stroke::new(1.0_f32, Color32::from_gray(150))); }
    rep.on_hover_text(nom)
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_theme(egui::Theme::Light);
        let mut app = Self::avec(Exemple::Losanges.creer(5, 8, true));
        app.reglages = langue::dossier_reglages();
        app.langue = Langue::lire(app.reglages.as_deref());
        app.titrer(&cc.egui_ctx);
        if let Some(f) = std::env::args_os().nth(1) { app.lire(Path::new(&f)); }
        app
    }

    fn avec(motif: Motif) -> Self {
        App {
            langue: Langue::Francais, reglages: None,
            sim: motif.simuler(),
            calcule: motif.clone(),
            stable: motif.clone(),
            enregistre: (motif.clone(), 0),
            motif,
            annuler: vec![], refaire: vec![],
            onglet: Onglet::Conception, portee: Portee::Ensemble,
            outil: None, faces: Faces::Deux, grille: false, survol: None, couleur: Some(0), rang: 0, passage: 0, zoom: 20.0,
            chemin: None, message: String::new(), fermer: false, confirmer: None, a_propos: false,
        }
    }

    fn titrer(&self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(self.langue.programme().into()));
    }

    /// Change la langue et la garde pour les prochains lancements.
    fn changer_langue(&mut self, choix: Langue, ctx: &egui::Context) {
        self.langue = choix;
        self.message.clear(); // écrit dans l'ancienne langue
        self.titrer(ctx);
        let ecrit = self.reglages.as_ref().map_or(Ok(()), |d| choix.enregistrer(d));
        if let Err(e) = ecrit { self.message = tr!(choix, "Choix de la langue non mémorisé : {e}", "Language choice not remembered: {e}"); }
    }

    fn charger(&mut self, m: Motif, passage: usize) {
        self.motif = m;
        self.motif.normaliser();
        self.passage = passage.min(self.motif.total());
        self.rang = 0;
        self.couleur = Some(0);
        self.annuler.clear();
        self.refaire.clear();
        self.stable = self.motif.clone();
        self.enregistre = (self.motif.clone(), self.passage);
        self.chemin = None;
    }

    /// Renvoie vrai si le motif est bien chargé.
    fn lire(&mut self, f: &Path) -> bool {
        let lg = self.langue;
        let lu = std::fs::read_to_string(f).map_err(|e| e.to_string())
            .and_then(|t| serde_json::from_str::<Fichier>(&t).map_err(|e| e.to_string()));
        match lu {
            Ok(x) if x.format == "tissage_plaquettes" && x.version == 1 => {
                self.charger(x.motif, x.passage);
                self.chemin = Some(f.into());
                self.message = tr!(lg, "Ouvert : {}", "Opened: {}", f.display());
                return true;
            }
            Ok(_) => self.message = lg.t("Ce fichier n'est pas un motif de cette version du programme.", "This file is not a pattern for this version of the program.").into(),
            Err(e) => self.message = tr!(lg, "Lecture impossible : {e}", "Cannot read the file: {e}"),
        }
        false
    }

    fn ouvrir(&mut self) {
        let lg = self.langue;
        if let Some(f) = rfd::FileDialog::new().add_filter(lg.t("Motif", "Pattern"), &["json"]).pick_file() { self.lire(&f); }
    }

    fn nom_fichier(&self, ext: &str) -> String {
        let lg = self.langue;
        let n: String = self.motif.nom.chars().map(|c| if c.is_alphanumeric() || " -_".contains(c) { c } else { '_' }).collect();
        format!("{}.{ext}", if n.trim().is_empty() { lg.t("motif", "pattern") } else { n.trim() })
    }

    /// Renvoie vrai si le fichier est bien écrit.
    fn enregistrer(&mut self, sous: bool) -> bool {
        let lg = self.langue;
        let f = match (&self.chemin, sous) {
            (Some(f), false) => f.clone(),
            _ => match rfd::FileDialog::new().add_filter(lg.t("Motif", "Pattern"), &["json"]).set_file_name(self.nom_fichier("json")).save_file() {
                Some(f) => f,
                None => return false,
            },
        };
        let x = Fichier { format: "tissage_plaquettes".into(), version: 1, motif: self.motif.clone(), passage: self.passage };
        match serde_json::to_string_pretty(&x).map_err(|e| e.to_string()).and_then(|t| std::fs::write(&f, t).map_err(|e| e.to_string())) {
            Ok(()) => {
                self.message = tr!(lg, "Enregistré : {}", "Saved: {}", f.display());
                self.chemin = Some(f);
                self.enregistre = (self.motif.clone(), self.passage);
                true
            }
            Err(e) => { self.message = tr!(lg, "Enregistrement impossible : {e}", "Cannot save: {e}"); false }
        }
    }

    fn exporter(&mut self) {
        let lg = self.langue;
        let Some(f) = rfd::FileDialog::new().add_filter(lg.t("Page HTML", "HTML page"), &["html"]).set_file_name(self.nom_fichier("html")).save_file() else { return };
        match std::fs::write(&f, fiche::html(&self.motif, &self.sim, lg)) {
            Ok(()) => {
                let cmd = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
                let _ = std::process::Command::new(cmd).arg(&f).spawn();
                self.message = tr!(lg, "Fiche créée : {} (à imprimer depuis le navigateur)", "Sheet created: {} (print it from the browser)", f.display());
            }
            Err(e) => self.message = tr!(lg, "Export impossible : {e}", "Cannot export: {e}"),
        }
    }

    fn modifie(&self) -> bool { self.enregistre.0 != self.motif || self.enregistre.1 != self.passage }

    fn demander(&mut self, a: Action, ctx: &egui::Context) {
        if self.modifie() { self.confirmer = Some(a) } else { self.executer(a, ctx) }
    }

    fn executer(&mut self, a: Action, ctx: &egui::Context) {
        match a {
            Action::Fermer => { self.fermer = true; ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
            Action::Ouvrir => self.ouvrir(),
            Action::Charger(m) => self.charger(*m, 0),
            // Sans chemin : « Enregistrer » demande où, et n'écrase pas l'exemple.
            Action::Exemple(f) => if self.lire(&f) { self.chemin = None },
        }
    }

    fn defaire(&mut self) {
        if let Some(m) = self.annuler.pop() {
            self.refaire.push(std::mem::replace(&mut self.motif, m));
            self.stable = self.motif.clone();
        }
    }

    fn refaire(&mut self) {
        if let Some(m) = self.refaire.pop() {
            self.annuler.push(std::mem::replace(&mut self.motif, m));
            self.stable = self.motif.clone();
        }
    }

    /// Recalcule si besoin et tient l'historique (un glisser = une seule étape).
    fn suivre(&mut self, ctx: &egui::Context) {
        if self.motif != self.calcule {
            self.motif.normaliser();
            self.sim = self.motif.simuler();
            self.calcule = self.motif.clone();
            self.passage = self.passage.min(self.motif.total());
            self.rang = self.rang.min(self.motif.rangs.len() - 1);
            if self.couleur.is_some_and(|c| c >= self.motif.palette.len()) { self.couleur = Some(0); }
        }
        if self.motif != self.stable && !ctx.input(|i| i.pointer.any_down()) {
            self.annuler.push(std::mem::replace(&mut self.stable, self.motif.clone()));
            if self.annuler.len() > 200 { self.annuler.remove(0); }
            self.refaire.clear();
        }
    }

    // ---------------------------------------------------------------- barre

    fn barre(&mut self, ctx: &egui::Context) {
        let lg = self.langue;
        use egui::{Key, KeyboardShortcut as K, Modifiers as M};
        let (o, s, z, y) = ctx.input_mut(|i| (
            i.consume_shortcut(&K::new(M::COMMAND, Key::O)), i.consume_shortcut(&K::new(M::COMMAND, Key::S)),
            i.consume_shortcut(&K::new(M::COMMAND, Key::Z)), i.consume_shortcut(&K::new(M::COMMAND, Key::Y)),
        ));
        if o { self.demander(Action::Ouvrir, ctx) }
        if s { self.enregistrer(false); }
        if z { self.defaire() }
        if y { self.refaire() }

        egui::TopBottomPanel::top("barre").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.menu_button(lg.t("Nouveau", "New"), |ui| {
                    ui.horizontal(|ui| {
                        for n in 3..=6 {
                            if bouton_carte(ui, n, self.motif.ame, false, lg).clicked() {
                                let mut m = Motif::nouveau(n, self.motif.cartes.len());
                                m.ame = self.motif.ame;
                                m.nom = lg.t("Sans titre", "Untitled").into();
                                self.demander(Action::Charger(Box::new(m)), ctx);
                                ui.close();
                            }
                        }
                    });
                });
                ui.menu_button(lg.t("Exemples", "Examples"), |ui| {
                    for e in Exemple::TOUS {
                        if ui.button(e.nom(lg)).clicked() {
                            let mut m = e.creer(self.motif.nb_trous, self.motif.cartes.len(), self.motif.ame);
                            m.nom = e.nom(lg).into();
                            self.demander(Action::Charger(Box::new(m)), ctx);
                            ui.close();
                        }
                    }
                    let fichiers = dossier_exemples().map(|d| lister_motifs(&d)).unwrap_or_default();
                    if !fichiers.is_empty() {
                        ui.separator();
                        ui.weak(lg.t("Dossier « exemples »", "“exemples” folder"));
                        egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                            for (nom, f) in fichiers {
                                if ui.button(nom).clicked() {
                                    self.demander(Action::Exemple(f), ctx);
                                    ui.close();
                                }
                            }
                        });
                    }
                });
                if ui.button(lg.t("Ouvrir…", "Open…")).on_hover_text("Ctrl+O").clicked() { self.demander(Action::Ouvrir, ctx) }
                if ui.button(lg.t("Enregistrer", "Save")).on_hover_text("Ctrl+S").clicked() { self.enregistrer(false); }
                if ui.button(lg.t("Enregistrer sous…", "Save as…")).clicked() { self.enregistrer(true); }
                if ui.button(lg.t("Fiche à imprimer…", "Printable sheet…")).clicked() { self.exporter() }
                ui.separator();
                if ui.add_enabled(!self.annuler.is_empty(), egui::Button::new(lg.t("Annuler", "Undo"))).on_hover_text("Ctrl+Z").clicked() { self.defaire() }
                if ui.add_enabled(!self.refaire.is_empty(), egui::Button::new(lg.t("Rétablir", "Redo"))).on_hover_text("Ctrl+Y").clicked() { self.refaire() }
                ui.separator();
                for (o, t) in [(Onglet::Conception, lg.t("Conception", "Design")), (Onglet::Tissage, lg.t("Tissage", "Weaving")), (Onglet::Aide, lg.t("Aide", "Help"))] {
                    ui.selectable_value(&mut self.onglet, o, egui::RichText::new(t).strong());
                }
                if ui.button(lg.t("À propos", "About")).clicked() { self.a_propos = true }
                ui.separator();
                for (choix, nom) in Langue::TOUTES {
                    if ui.selectable_label(lg == choix, nom).clicked() && lg != choix { self.changer_langue(choix, ctx) }
                }
            });
            ui.add_space(4.0);
        });
    }

    fn alertes(&mut self, ctx: &egui::Context) {
        let lg = self.langue;
        egui::TopBottomPanel::bottom("alertes").show(ctx, |ui| {
            ui.add_space(3.0);
            let m = &self.motif;
            let mut liste: Vec<String> = vec![];
            if let Some(f) = self.sim.flottes.iter().max_by_key(|f| f.longueur) {
                liste.push(tr!(lg, "{} flotté(s) de plus de {} passages ; le plus long : {} passages {}, carte {}, trou {}, à partir du passage {}.", "{} float(s) longer than {} picks; the longest: {} picks {}, card {}, hole {}, from pick {}.",
                    self.sim.flottes.len(), m.limite_flotte, f.longueur, if f.dessus { lg.t("dessus", "on top") } else { lg.t("dessous", "underneath") }, f.carte + 1, f.trou + 1, f.debut + 1));
            }
            if let Some((c, t)) = self.sim.torsion.iter().enumerate().max_by(|a, b| a.1.1.abs().total_cmp(&b.1.1.abs())) {
                if t.1.abs() > m.limite_torsion {
                    liste.push(tr!(lg, "Torsion : la carte {} atteint {:.1} tours. Laisser tourner l'émerillon ou ajouter le retour.", "Twist: card {} reaches {:.1} turns. Let the swivel spin or add the return.", c + 1, t.1.abs()));
                }
            }
            let mini = self.sim.foules.iter().map(|f| f.ecart).fold(f32::INFINITY, f32::min) * m.rayon_mm;
            if mini < 20.0 { liste.push(tr!(lg, "Foule étroite : {mini:.0} mm seulement à la carte.", "Narrow shed: only {mini:.0} mm at the card.")); }
            if m.ame && !self.sim.ame_liee {
                liste.push(lg.t("Info : le fil d'âme ne croise pas la trame ; il est tenu par les fils enroulés autour. Foule « alternée » pour le lier.", "Info: the core thread does not cross the weft; it is held by the threads wrapped around it. Use the “alternating” shed to bind it.").into());
            }
            if liste.is_empty() { ui.label(lg.t("Aucune alerte.", "No warnings.")); }
            for a in liste {
                let c = if a.starts_with("Info") { ui.visuals().weak_text_color() } else { ACCENT };
                ui.colored_label(c, a);
            }
            if !self.message.is_empty() { ui.label(&self.message); }
            ui.add_space(3.0);
        });
    }

    // ------------------------------------------------------------- réglages

    fn palette(&mut self, ui: &mut egui::Ui) {
        let lg = self.langue;
        ui.strong(lg.t("Couleurs", "Colours"));
        let np = self.motif.palette.len();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
            for i in (0..np).map(Some).chain([None]) {
                let (rep, p) = ui.allocate_painter(vec2(32.0, 32.0), Sense::click());
                if rep.clicked() { self.couleur = i }
                let fond = i.map_or(Color32::WHITE, |i| col(self.motif.palette[i]));
                let q = rep.rect.shrink(3.0);
                p.rect_filled(q, 4.0, fond);
                p.rect_stroke(q, 4.0, Stroke::new(1.0_f32, Color32::from_gray(150)), StrokeKind::Inside);
                p.text(q.center(), Align2::CENTER_CENTER, i.map_or("×".into(), |i| (i + 1).to_string()), FontId::proportional(13.0), contraste(fond));
                if self.couleur == i { p.rect_stroke(rep.rect.shrink(1.0), 6.0, Stroke::new(2.5_f32, ACCENT), StrokeKind::Inside); }
                rep.on_hover_text(i.map_or(lg.t("Trou vide", "Empty hole").into(), |i| tr!(lg, "Fil {} : cliquer, puis poser dans la grille d'enfilage", "Thread {}: click, then place it in the threading grid", i + 1)));
            }
        });
        let m = &mut self.motif;
        ui.horizontal(|ui| {
            match self.couleur {
                Some(i) if i < np => { ui.label(tr!(lg, "Teinte du fil {}", "Colour of thread {}", i + 1)); ui.color_edit_button_srgb(&mut m.palette[i]); }
                _ => { ui.label(lg.t("Trou vide choisi", "Empty hole selected")); }
            }
        });
        ui.horizontal(|ui| {
            if ui.add_enabled(np < 12, egui::Button::new(lg.t("Ajouter", "Add"))).clicked() { m.palette.push([150, 150, 150]); self.couleur = Some(np); }
            if ui.add_enabled(np > 1, egui::Button::new(lg.t("Retirer", "Remove"))).on_hover_text(lg.t("Retire la dernière couleur", "Removes the last colour")).clicked() { m.palette.pop(); }
            ui.separator();
            ui.label(lg.t("Trame", "Weft"));
            ui.color_edit_button_srgb(&mut m.trame);
        });
    }

    fn outils(&mut self, ui: &mut egui::Ui) {
        let lg = self.langue;
        ui.strong(lg.t("Rotations", "Turns"));
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.outil, None, lg.t("Choisir", "Select")).on_hover_text(lg.t("Un clic choisit la ligne sans rien changer", "A click selects the row without changing anything"));
            for (v, t) in [(1, lg.t("AV avant", "F forward")), (-1, lg.t("AR arrière", "B backward")), (0, lg.t("– repos", "– idle"))] {
                ui.selectable_value(&mut self.outil, Some(v), t).on_hover_text(lg.t("Cliquer ou glisser dans l'aperçu ou dans la grille", "Click or drag in the preview or in the grid"));
            }
        });
        if self.outil.is_some() {
            ui.horizontal_wrapped(|ui| {
                for (p, t, aide) in [(Portee::Ensemble, lg.t("Ensemble", "All"), lg.t("Un clic règle toute la ligne", "A click sets the whole row")), (Portee::Paquets, lg.t("Par paquets", "By pack"), lg.t("Un clic règle les cartes du même paquet", "A click sets the cards of the same pack")), (Portee::Individuel, lg.t("Individuel", "Single"), lg.t("Un clic règle une seule carte", "A click sets one card only"))] {
                    ui.selectable_value(&mut self.portee, p, t).on_hover_text(aide);
                }
            });
        }
    }

    fn reglages(&mut self, ui: &mut egui::Ui) {
        let lg = self.langue;
        ui.horizontal(|ui| { ui.label(lg.t("Nom", "Name")); ui.text_edit_singleline(&mut self.motif.nom); });
        ui.separator();
        self.palette(ui);
        ui.separator();
        self.outils(ui);
        ui.separator();
        egui::CollapsingHeader::new(lg.t("Cartes", "Cards")).default_open(true).show(ui, |ui| self.reglages_cartes(ui));
        egui::CollapsingHeader::new(lg.t("Répétitions et alertes", "Repeats and warnings")).show(ui, |ui| {
            let m = &mut self.motif;
            egui::Grid::new("lim").num_columns(2).show(ui, |ui| {
                ui.label(lg.t("Répétitions", "Repeats")); ui.add(egui::DragValue::new(&mut m.repetitions).range(1..=50)); ui.end_row();
                ui.label(lg.t("Flotté maximal", "Longest float")); ui.add(egui::DragValue::new(&mut m.limite_flotte).range(1..=50).suffix(lg.t(" passages", " picks"))); ui.end_row();
                ui.label(lg.t("Torsion maximale", "Maximum twist")); ui.add(egui::DragValue::new(&mut m.limite_torsion).range(0.5..=100.0).speed(0.1).suffix(lg.t(" tours", " turns"))); ui.end_row();
            });
        });
    }

    fn reglages_cartes(&mut self, ui: &mut egui::Ui) {
        let lg = self.langue;
        let m = &mut self.motif;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            for n in 3..=6 {
                if bouton_carte(ui, n, m.ame, m.nb_trous == n, lg).clicked() && m.nb_trous != n {
                    m.nb_trous = n;
                    m.rayon_mm = rayon_conseille(n);
                }
            }
        });
        ui.checkbox(&mut m.ame, lg.t("Trou central (fil d'âme)", "Centre hole (core thread)"));
        let mut nc = m.cartes.len();
        ui.horizontal(|ui| {
            ui.label(lg.t("Nombre de cartes", "Number of cards"));
            ui.add(egui::DragValue::new(&mut nc).range(1..=MAX_CARTES));
            if ui.small_button("–").clicked() { nc = nc.saturating_sub(1).max(1) }
            if ui.small_button("+").clicked() { nc = (nc + 1).min(MAX_CARTES) }
        });
        if nc != m.cartes.len() {
            let modele = m.cartes.last().cloned().unwrap_or_else(Motif::carte_neuve);
            m.cartes.resize(nc, modele);
        }
        ui.horizontal(|ui| {
            ui.label(lg.t("Départ", "Start"));
            ui.selectable_value(&mut m.pointe, false, lg.t("sur un côté", "on a side"));
            ui.selectable_value(&mut m.pointe, true, lg.t("sur la pointe", "on a point"));
        });
        ui.horizontal(|ui| {
            ui.label(lg.t("Foule", "Shed"));
            let noms = [(Foule::Auto, lg.t("la plus ouverte", "widest")), (Foule::Basse, lg.t("basse", "low")), (Foule::Haute, lg.t("haute", "high")), (Foule::Alternee, lg.t("alternée", "alternating"))];
            egui::ComboBox::from_id_salt("foule").selected_text(noms.iter().find(|n| n.0 == m.foule).unwrap().1).show_ui(ui, |ui| {
                for (f, n) in noms { ui.selectable_value(&mut m.foule, f, n); }
            });
        });
        ui.horizontal(|ui| {
            ui.label(lg.t("Rayon des trous", "Hole radius"));
            ui.add(egui::DragValue::new(&mut m.rayon_mm).range(10.0..=100.0).speed(0.2).suffix(" mm"));
        });
        if let Some(f) = self.sim.foules.first() {
            let haut = (0..self.calcule.nb_trous).filter(|&k| self.calcule.dessus(&self.sim, 0, k, 0)).count();
            ui.weak(tr!(lg, "1er passage : {haut} fils dessus, {} dessous, ouverture {:.0} mm", "1st pick: {haut} threads on top, {} underneath, opening {:.0} mm", self.calcule.nb_trous - haut, f.ecart * m.rayon_mm));
            let autre = self.calcule.ouverture(1, 0).ecart;
            if autre > f.ecart * 1.1 {
                ui.weak(tr!(lg, "Départ {} : {:.0} mm", "Start {}: {:.0} mm", if m.pointe { lg.t("sur un côté", "on a side") } else { lg.t("sur la pointe", "on a point") }, autre * m.rayon_mm));
            }
        }
    }

    // -------------------------------------------------------------- grilles

    fn outils_rangs(&mut self, ui: &mut egui::Ui) {
        let lg = self.langue;
        let m = &mut self.motif;
        let r = self.rang.min(m.rangs.len() - 1);
        ui.horizontal_wrapped(|ui| {
            ui.label(tr!(lg, "Ligne {}", "Row {}", r + 1));
            let place = m.rangs.len() < MAX_RANGS;
            if ui.add_enabled(place, egui::Button::new(lg.t("Dupliquer", "Duplicate"))).clicked() { let x = m.rangs[r].clone(); m.rangs.insert(r + 1, x); self.rang = r + 1; }
            if ui.add_enabled(m.rangs.len() > 1, egui::Button::new(lg.t("Supprimer", "Delete"))).clicked() { m.rangs.remove(r); }
            let mut demi = m.rangs.get(r).is_some_and(|x| x.demi);
            if ui.checkbox(&mut demi, lg.t("Demi-pas", "Half step")).on_hover_text(lg.t("Toutes les cartes tournent d'un demi-pas : elles passent du côté à la pointe, ou l'inverse", "All cards turn by half a step: they go from side to point, or the reverse")).changed() { m.rangs[r].demi = demi; }
            if ui.button(lg.t("Ajouter le retour", "Add the return")).on_hover_text(lg.t("Ajoute les mêmes rotations en sens inverse : la torsion revient à zéro", "Adds the same turns in reverse: the twist goes back to zero")).clicked() { m.ajouter_retour() }
        });
    }

    /// Pose la rotation choisie sur la ligne `r`, à partir de la carte `c`.
    fn poser_rotation(&mut self, r: usize, c: usize) {
        let Some(v) = self.outil else { return };
        let m = &mut self.motif;
        if r >= m.rangs.len() || c >= m.cartes.len() || (m.rangs[r].demi && v == 0) { return }
        let paquet = m.cartes[c].paquet;
        for i in 0..m.cartes.len() {
            let touche = match self.portee { Portee::Ensemble => true, Portee::Paquets => m.cartes[i].paquet == paquet, Portee::Individuel => i == c };
            if touche { m.rangs[r].rot[i] = v; }
        }
    }

    /// Tableau des passages : quelles cartes tourner dans chaque sens, première ligne en bas.
    fn tableau_passages(&mut self, ui: &mut egui::Ui) {
        let lg = self.langue;
        const NUM: f32 = 66.0;
        let texte = ui.visuals().text_color();
        let faible = ui.visuals().weak_text_color();
        let police = FontId::proportional(13.0);
        let m = &self.motif;
        let nr = m.rangs.len();
        let mut sens = vec![(1i8, lg.t("Avant", "Forward")), (-1, lg.t("Arrière", "Backward"))];
        if m.rangs.iter().any(|r| r.rot.contains(&0)) { sens.push((0, lg.t("Repos", "Idle"))); }
        // Une colonne par sens, aussi large que son texte le plus long.
        let colonnes: Vec<(f32, &str, Vec<_>)> = sens.into_iter().map(|(v, titre)| {
            let cases: Vec<_> = m.rangs.iter().map(|r| ui.painter().layout_no_wrap(plages(&r.rot, v, lg), police.clone(), texte)).collect();
            (cases.iter().map(|g| g.size().x).fold(70.0, f32::max) + 18.0, titre, cases)
        }).collect();
        let large = (NUM + colonnes.iter().map(|c| c.0).sum::<f32>()).max(ui.available_width());

        egui::ScrollArea::horizontal().id_salt("tab_l").auto_shrink([false, false]).show(ui, |ui| {
            ui.vertical(|ui| {
                let (rep, p) = ui.allocate_painter(vec2(large, LIG), Sense::hover());
                let o = rep.rect.min;
                p.text(pos2(o.x + 8.0, rep.rect.center().y), Align2::LEFT_CENTER, lg.t("Ligne", "Row"), police.clone(), faible);
                let mut x = o.x + NUM;
                for (l, titre, _) in &colonnes {
                    p.text(pos2(x, rep.rect.center().y), Align2::LEFT_CENTER, titre, police.clone(), faible);
                    x += l;
                }
                egui::ScrollArea::vertical().id_salt("tab_h").auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
                    let (rep, p) = ui.allocate_painter(vec2(large, nr as f32 * LIG), Sense::click());
                    let o = rep.rect.min;
                    if let (true, Some(pos)) = (rep.clicked(), rep.interact_pointer_pos()) {
                        let l = ((pos.y - o.y) / LIG).max(0.0) as usize;
                        self.rang = nr - 1 - l.min(nr - 1);
                    }
                    let visible = ui.clip_rect();
                    for r in 0..nr {
                        let q = Rect::from_min_size(pos2(o.x, o.y + (nr - 1 - r) as f32 * LIG), vec2(large, LIG));
                        if !q.intersects(visible) { continue; }
                        if r == self.rang { p.rect_filled(q, 3.0, CHOISI); } else if r % 2 == 1 { p.rect_filled(q, 0.0, ui.visuals().faint_bg_color); }
                        p.text(pos2(q.left() + 8.0, q.center().y), Align2::LEFT_CENTER, format!("{}{}", r + 1, if self.motif.rangs[r].demi { "  (½)" } else { "" }), police.clone(), texte);
                        let mut x = q.left() + NUM;
                        for (l, _, cases) in &colonnes {
                            p.galley(pos2(x, q.center().y - cases[r].size().y / 2.0), cases[r].clone(), texte);
                            x += l;
                        }
                    }
                });
            });
        });
    }

    /// Grille des rotations : première ligne en bas, comme le tissu.
    fn grille_rotations(&mut self, ui: &mut egui::Ui) {
        let lg = self.langue;
        let nc = self.motif.cartes.len();
        let nr = self.motif.rangs.len();
        let (rep, p) = ui.allocate_painter(vec2(MARGE + nc as f32 * COL + 4.0, nr as f32 * LIG + 2.0), Sense::click_and_drag());
        let o = rep.rect.min;
        if let Some(pos) = rep.interact_pointer_pos() {
            let l = ((pos.y - o.y) / LIG).floor();
            let c = ((pos.x - o.x - MARGE) / COL).floor();
            if l >= 0.0 && (l as usize) < nr {
                let r = nr - 1 - l as usize;
                if rep.clicked() || rep.dragged() || rep.is_pointer_button_down_on() { self.rang = r; }
                if c >= 0.0 && (c as usize) < nc && rep.is_pointer_button_down_on() { self.poser_rotation(r, c as usize) }
            }
        }
        let visible = ui.clip_rect();
        let texte = ui.visuals().text_color();
        let m = &self.motif;
        for (r, rang) in m.rangs.iter().enumerate() {
            let y = o.y + (nr - 1 - r) as f32 * LIG;
            if y > visible.bottom() || y + LIG < visible.top() { continue; }
            let titre = Rect::from_min_size(pos2(o.x, y), vec2(MARGE - 4.0, LIG - 1.0));
            if r == self.rang { p.rect_filled(titre, 3.0, CHOISI); }
            p.text(titre.right_center() - vec2(6.0, 0.0), Align2::RIGHT_CENTER, format!("{}{}", r + 1, if rang.demi { lg.t("  (½ pas)", "  (½ step)") } else { "" }), FontId::proportional(13.0), texte);
            for (c, &v) in rang.rot.iter().enumerate() {
                let q = Rect::from_min_size(pos2(o.x + MARGE + c as f32 * COL, y), vec2(COL - 1.0, LIG - 1.0));
                let fond = match v { 1 => AVANT, -1 => ARRIERE, _ => REPOS };
                p.rect_filled(q, 2.0, fond);
                p.rect_stroke(q, 2.0, Stroke::new(1.0_f32, Color32::from_gray(150)), StrokeKind::Inside);
                p.text(q.center(), Align2::CENTER_CENTER, fiche::symbole(v, lg), FontId::proportional(12.0), contraste(fond));
            }
        }
    }

    fn grille_enfilage(&mut self, ui: &mut egui::Ui) {
        let lg = self.langue;
        let nc = self.motif.cartes.len();
        let n = self.motif.nb_trous;
        let na = n + self.motif.ame as usize;
        let lignes = na + 5;
        let (rep, p) = ui.allocate_painter(vec2(MARGE + nc as f32 * COL + 4.0, lignes as f32 * LIG + 2.0), Sense::click_and_drag());
        let o = rep.rect.min;
        let visee = |pos: Pos2| {
            let l = ((pos.y - o.y) / LIG).floor();
            let c = ((pos.x - o.x - MARGE) / COL).floor();
            (l >= 0.0 && c >= 0.0 && (l as usize) < lignes && (c as usize) < nc).then_some((l as usize, c as usize))
        };
        if let Some((l, c)) = rep.interact_pointer_pos().and_then(visee) {
            let carte = &mut self.motif.cartes[c];
            if l >= 1 && l <= n && rep.is_pointer_button_down_on() { carte.fils[l - 1] = self.couleur; }
            if l == n + 1 && na > n && rep.is_pointer_button_down_on() { carte.ame = self.couleur; }
            let d = rep.secondary_clicked();
            if rep.clicked() || d {
                if l == na + 1 { carte.enfilage = if carte.enfilage == Enfilage::S { Enfilage::Z } else { Enfilage::S } }
                if l == na + 2 { carte.depart = (carte.depart + if d { n - 1 } else { 1 }) % n }
                if l == na + 3 { carte.paquet = (carte.paquet + if d { MAX_PAQUETS - 1 } else { 1 }) % MAX_PAQUETS }
            }
        }
        let texte = ui.visuals().text_color();
        let m = &self.motif;
        for l in 0..lignes {
            let y = o.y + l as f32 * LIG;
            let titre = if l == 0 { lg.t("Carte", "Card").into() } else if l <= n { tr!(lg, "Trou {l}", "Hole {l}") } else if l <= na { lg.t("Centre", "Centre").into() }
                else { [lg.t("Enfilage", "Threading"), lg.t("Trou en haut", "Hole on top"), lg.t("Paquet", "Pack"), lg.t("Torsion nette", "Net twist")][l - na - 1].to_string() };
            p.text(pos2(o.x + MARGE - 10.0, y + LIG / 2.0), Align2::RIGHT_CENTER, titre, FontId::proportional(13.0), texte);
            for (c, carte) in m.cartes.iter().enumerate() {
                let q = Rect::from_min_size(pos2(o.x + MARGE + c as f32 * COL, y), vec2(COL - 1.0, LIG - 1.0));
                let fil = if l >= 1 && l <= n { Some(carte.fils[l - 1]) } else if l > n && l <= na { Some(carte.ame) } else { None };
                let (fond, t) = match fil {
                    Some(Some(i)) => (col(m.palette[i.min(m.palette.len() - 1)]), (i + 1).to_string()),
                    Some(None) => (Color32::WHITE, "×".into()),
                    None if l == 0 => (Color32::TRANSPARENT, (c + 1).to_string()),
                    None => match l - na {
                        1 => (if carte.enfilage == Enfilage::S { AVANT } else { ARRIERE }, format!("{:?}", carte.enfilage)),
                        2 => (Color32::WHITE, (carte.depart + 1).to_string()),
                        3 => (Color32::WHITE, ((b'A' + carte.paquet) as char).to_string()),
                        _ => (Color32::TRANSPARENT, self.sim.torsion.get(c).map_or(String::new(), |t| format!("{:+.1}", t.0))),
                    },
                };
                if fond != Color32::TRANSPARENT {
                    p.rect_filled(q, 2.0, fond);
                    p.rect_stroke(q, 2.0, Stroke::new(1.0_f32, Color32::from_gray(150)), StrokeKind::Inside);
                }
                p.text(q.center(), Align2::CENTER_CENTER, t, FontId::proportional(12.0), if fond == Color32::TRANSPARENT { texte } else { contraste(fond) });
            }
        }
        rep.on_hover_text_at_pointer(lg.t("Trous : poser la couleur choisie (on peut glisser).\nEnfilage, trou en haut, paquet : clic pour changer, clic droit pour revenir.", "Holes: place the selected colour (you can drag).\nThreading, hole on top, pack: click to change, right-click to go back."));
    }

    fn apercu(&mut self, ui: &mut egui::Ui) {
        let lg = self.langue;
        ui.horizontal_wrapped(|ui| {
            for (f, t) in [(Faces::Deux, lg.t("Les deux faces", "Both sides")), (Faces::Endroit, lg.t("Endroit", "Front")), (Faces::Envers, lg.t("Envers", "Back"))] { ui.selectable_value(&mut self.faces, f, t); }
            ui.separator();
            ui.add(egui::Slider::new(&mut self.zoom, 6.0..=48.0).show_value(false).text("zoom"));
            if let Some((q, c)) = self.survol { ui.weak(tr!(lg, "Carte {}, passage {}, ligne {}", "Card {}, pick {}, row {}", c + 1, q + 1, q % self.calcule.rangs.len() + 1)); }
        });
        // Pendant cette image, le motif affiché est celui qui a été simulé.
        let m = &self.calcule;
        let (lx, ly) = (self.zoom, self.zoom * 0.62);
        let (nc, total) = (m.cartes.len(), m.total());
        let larg = nc as f32 * lx;
        let pas = larg + lx.max(24.0);
        let faces: &[bool] = match self.faces { Faces::Deux => &[false, true], Faces::Endroit => &[false], Faces::Envers => &[true] };
        let dessin = 30.0 + pas * faces.len() as f32;
        let gauche = 30.0 + ((ui.available_width() - dessin - 16.0) / 2.0).max(0.0);
        let (titres, pt) = ui.allocate_painter(vec2(ui.available_width(), 18.0), Sense::hover());
        let texte = ui.visuals().text_color();
        let mut vise = None;
        let mut clic = false;
        let sortie = egui::ScrollArea::both().id_salt("apercu").auto_shrink([false, false]).stick_to_bottom(true).show_viewport(ui, |ui, vue| {
            // Un motif court reste posé en bas, près de l'enfilage.
            let h = (total as f32 * ly + 16.0).max(vue.height());
            let (rep, p) = ui.allocate_painter(vec2(gauche - 30.0 + dessin, h), Sense::click_and_drag());
            let o = rep.rect.min;
            if let Some(pos) = rep.interact_pointer_pos().or(rep.hover_pos()) {
                let q = ((o.y + h - 8.0 - pos.y) / ly).floor();
                for (i, &envers) in faces.iter().enumerate() {
                    let c = ((pos.x - o.x - gauche - i as f32 * pas) / lx).floor();
                    if q >= 0.0 && (q as usize) < total && c >= 0.0 && (c as usize) < nc {
                        vise = Some((q as usize, if envers { nc - 1 - c as usize } else { c as usize }));
                    }
                }
                clic = rep.is_pointer_button_down_on();
            }
            let p1 = (((h - vue.bottom()) / ly).floor().max(1.0) as usize - 1).min(total);
            let p2 = (((h - vue.top()) / ly).ceil().max(0.0) as usize + 1).min(total);
            let mut lignes = vec![];
            for q in p1..p2 {
                let y = o.y + h - 8.0 - (q as f32 + 0.5) * ly;
                if q % m.rangs.len() == self.rang {
                    for i in 0..faces.len() {
                        let x = o.x + gauche + i as f32 * pas;
                        p.rect_filled(Rect::from_min_max(pos2(x - 6.0, y - ly / 2.0), pos2(x + larg + 6.0, y + ly / 2.0)), 2.0, ACCENT);
                    }
                }
                if (q + 1) % 5 == 0 { p.text(pos2(o.x + gauche - 8.0, y), Align2::RIGHT_CENTER, q + 1, FontId::proportional(11.0), ui.visuals().weak_text_color()); }
                for c in 0..nc {
                    for (i, &envers) in faces.iter().enumerate() {
                        let place = if envers { nc - 1 - c } else { c };
                        let x = o.x + gauche + i as f32 * pas + (place as f32 + 0.5) * lx;
                        rendu::cellule(m, &self.sim, c, q, envers, (x, y), lx, ly, &mut lignes);
                    }
                }
                if q > 0 && q % m.rangs.len() == 0 {
                    p.hline(o.x + gauche - 24.0..=o.x + gauche - 1.0, y + ly / 2.0, Stroke::new(1.0_f32, Color32::from_gray(140)));
                }
            }
            let mut mesh = Mesh::default();
            for l in lignes { trait_epais(&mut mesh, l.a.into(), l.b.into(), l.epaisseur, col(l.couleur)); }
            p.add(mesh);
            o.x
        });
        for (i, &envers) in faces.iter().enumerate() {
            let x = sortie.inner + gauche + i as f32 * pas + larg / 2.0;
            pt.text(pos2(x, titres.rect.center().y), Align2::CENTER_CENTER, if envers { lg.t("Envers", "Back") } else { lg.t("Endroit", "Front") }, FontId::proportional(13.0), texte);
        }
        if self.survol != vise { ui.ctx().request_repaint(); }
        self.survol = vise;
        if let (true, Some((q, c))) = (clic, vise) {
            let r = q % self.calcule.rangs.len();
            self.rang = r.min(self.motif.rangs.len() - 1);
            self.poser_rotation(r, c);
        }
    }

    fn conception(&mut self, ctx: &egui::Context) {
        let lg = self.langue;
        egui::SidePanel::left("reglages").default_width(250.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| { ui.add_space(6.0); self.reglages(ui) });
        });
        // Sur un petit écran, l'enfilage défile et laisse au moins la moitié de la hauteur à l'aperçu.
        let voulu = (self.motif.nb_trous + 5 + self.motif.ame as usize) as f32 * LIG + 46.0;
        let haut = voulu.min(ctx.available_rect().height() * 0.5);
        egui::TopBottomPanel::bottom("enfilage").exact_height(haut).show(ctx, |ui| {
            ui.add_space(4.0);
            ui.strong(lg.t("Enfilage des cartes", "Card threading"));
            egui::ScrollArea::both().id_salt("enf").auto_shrink([false, false]).show(ui, |ui| self.grille_enfilage(ui));
        });
        egui::SidePanel::right("passages").default_width(330.0).min_width(240.0).show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.strong(lg.t("Passages", "Picks"));
                ui.selectable_value(&mut self.grille, false, lg.t("Tableau", "Table")).on_hover_text(lg.t("Les cartes à tourner dans chaque sens", "The cards to turn in each direction"));
                ui.selectable_value(&mut self.grille, true, lg.t("Grille", "Grid")).on_hover_text(lg.t("Le sens de chaque carte, modifiable avec les outils de rotation", "The direction of each card, editable with the turning tools"));
            });
            self.outils_rangs(ui);
            ui.separator();
            if self.grille {
                egui::ScrollArea::both().id_salt("rot").auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| self.grille_rotations(ui));
            } else {
                self.tableau_passages(ui);
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| self.apercu(ui));
    }

    // -------------------------------------------------------------- tissage

    fn tissage(&mut self, ctx: &egui::Context) {
        let lg = self.langue;
        let total = self.motif.total();
        // Aucun bouton ne garde le focus : sinon Espace actionnerait le dernier cliqué.
        ctx.memory_mut(|m| if let Some(id) = m.focused() { m.surrender_focus(id) });
        let (plus, moins) = ctx.input(|i| (
            i.key_pressed(egui::Key::Space) || i.key_pressed(egui::Key::ArrowRight),
            i.key_pressed(egui::Key::ArrowLeft),
        ));
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.add_space(8.0);
                let m = &self.calcule;
                let fini = self.passage >= total;
                let q = self.passage.min(total - 1); // passage à faire
                let nr = m.rangs.len();
                ui.heading(if fini { tr!(lg, "Terminé : {total} passages tissés", "Finished: {total} picks woven") } else { tr!(lg, "Passage {} sur {total}", "Pick {} of {total}", q + 1) });
                ui.label(tr!(lg, "Ligne {} du motif, répétition {} sur {}", "Pattern row {}, repeat {} of {}", q % nr + 1, q / nr + 1, m.repetitions));
                ui.add(egui::ProgressBar::new(self.passage as f32 / total as f32).desired_height(8.0));
                ui.add_space(8.0);
                let mut aller = self.passage;
                ui.horizontal(|ui| {
                    if ui.add_enabled(aller > 0, egui::Button::new(lg.t("Revenir", "Go back"))).clicked() || (moins && aller > 0) { aller -= 1 }
                    let b = egui::Button::new(egui::RichText::new(lg.t("Passage fait", "Pick done")).strong()).min_size(vec2(160.0, 34.0));
                    let r = ui.add_enabled(!fini, b);
                    if (r.clicked() || plus) && !fini { aller += 1 }
                    if ui.button(lg.t("Recommencer", "Start over")).clicked() { aller = 0 }
                    ui.weak(lg.t("Clavier : espace ou flèche droite pour avancer, flèche gauche pour revenir", "Keyboard: space or right arrow to move on, left arrow to go back"));
                });
                ui.add_space(12.0);

                let rang = &m.rangs[q % nr];
                let fr = m.fraction(rang.demi, lg);
                let consigne = if rang.rot.iter().all(|v| *v == rang.rot[0]) {
                    match rang.rot[0] { 1 => tr!(lg, "1. Toutes les cartes : {fr} en AVANT", "1. All cards: {fr} FORWARD"), -1 => tr!(lg, "1. Toutes les cartes : {fr} en ARRIÈRE", "1. All cards: {fr} BACKWARD"), _ => lg.t("1. Ne pas tourner", "1. Do not turn").into() }
                } else {
                    let liste = |v: i8| rang.rot.iter().enumerate().filter(|x| *x.1 == v).map(|x| (x.0 + 1).to_string()).collect::<Vec<_>>().join(", ");
                    let mut t = vec![];
                    for (v, nom) in [(1, lg.t("AVANT", "FORWARD")), (-1, lg.t("ARRIÈRE", "BACKWARD")), (0, lg.t("repos", "idle"))] { let l = liste(v); if !l.is_empty() { t.push(tr!(lg, "{nom} : {l}", "{nom}: {l}")) } }
                    tr!(lg, "1. Tourner de {fr}.  {}", "1. Turn by {fr}.  {}", t.join("   |   "))
                };
                ui.label(egui::RichText::new(consigne).size(20.0).color(ACCENT));
                ui.label(egui::RichText::new(lg.t("2. Vérifier les numéros du haut ci-dessous", "2. Check the top hole numbers below")).size(16.0));
                ui.label(egui::RichText::new(tr!(lg, "3. Passer la trame {}", "3. Pass the weft {}", if q % 2 == 0 { lg.t("de droite à gauche", "from right to left") } else { lg.t("de gauche à droite", "from left to right") })).size(16.0));
                ui.add_space(10.0);
                ui.weak(lg.t("Cartes après rotation, vues de la droite : tisserand à gauche, tissage vers la droite. Trait orange : passage de la trame.", "Cards after turning, seen from the right: weaver on the left, warp going away to the right. Orange line: path of the weft."));
                ui.horizontal_wrapped(|ui| {
                    for c in 0..m.cartes.len() { self.dessin_carte(ui, c, q, rang.rot[c]); }
                });
                self.passage = aller;
            });
        });
    }

    fn dessin_carte(&self, ui: &mut egui::Ui, c: usize, q: usize, rot: i8) {
        let lg = self.langue;
        let m = &self.calcule;
        let (rep, p) = ui.allocate_painter(vec2(132.0, 178.0), Sense::hover());
        let texte = ui.visuals().text_color();
        let centre = rep.rect.min + vec2(66.0, 82.0);
        let r = 42.0;
        p.text(rep.rect.min + vec2(66.0, 10.0), Align2::CENTER_CENTER, tr!(lg, "Carte {} ({:?})", "Card {} ({:?})", c + 1, m.cartes[c].enfilage), FontId::proportional(13.0), texte);
        let etat = self.sim.etats[q + 1][c] as f32;
        let pos = |k: usize, rayon: f32| { let a = m.angle(k, etat).to_radians(); centre + vec2(a.cos(), -a.sin()) * rayon };
        p.add(egui::Shape::convex_polygon((0..m.nb_trous).rev().map(|k| pos(k, r + 17.0)).collect(), match rot { 1 => AVANT, -1 => ARRIERE, _ => REPOS }, Stroke::new(1.5_f32, Color32::from_gray(110))));
        let y = centre.y - self.sim.foules[q].seuil * r;
        p.hline(centre.x - 60.0..=centre.x + 60.0, y, Stroke::new(2.5_f32, ACCENT));
        let trou = |o: Pos2, f: Option<usize>, t: String| {
            let fond = f.map_or(Color32::WHITE, |i| col(m.palette[i]));
            p.circle(o, 10.0, fond, Stroke::new(1.0_f32, ENCRE));
            p.text(o, Align2::CENTER_CENTER, t, FontId::proportional(13.0), contraste(fond));
        };
        for k in 0..m.nb_trous { trou(pos(k, r), m.cartes[c].fils[k], (k + 1).to_string()); }
        if m.ame { trou(centre, m.cartes[c].ame, "C".into()); }
        let haut: Vec<String> = (0..m.nb_trous).filter(|&k| m.dessus(&self.sim, c, k, q)).map(|k| (k + 1).to_string()).collect();
        p.text(rep.rect.min + vec2(66.0, 152.0), Align2::CENTER_CENTER, tr!(lg, "{}   haut : {}", "{}   top: {}", fiche::symbole(rot, lg), haut.join(" ")), FontId::proportional(14.0), texte);
    }

    fn fenetre_a_propos(&mut self, ctx: &egui::Context) {
        let lg = self.langue;
        egui::Window::new(lg.t("À propos de PGTP", "About PGTP")).id(egui::Id::new("a_propos")).open(&mut self.a_propos)
            .collapsible(false).resizable(false).default_width(520.0).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            ui.heading("PGTP 1.1");
            ui.label(lg.t("Programme de Gestion de Tissage avec Plaquettes", "Tablet Weaving Management Program"));
            ui.add_space(8.0);
            ui.strong(lg.t("La genèse de PGTP", "How PGTP came about"));
            for t in [
                lg.t("PGTP est né en décembre 2026 d'une question : peut-on tisser avec des plaquettes pentagonales, à cinq trous ?",
                    "PGTP was born in December 2026 from a question: can you weave with pentagonal cards, with five holes?"),
                lg.t("Il en est sorti une première plaquette à imprimer en 3D, numérotée sur la tranche. Elle a ensuite reçu un trou central, pour un fil d'âme, et un petit métier pour huit cartes a été dessiné autour d'elle.",
                    "It led to a first card to print in 3D, numbered on the edge. The card was then given a centre hole, for a core thread, and a small loom for eight cards was designed around it."),
                lg.t("Il manquait un outil pour imaginer les motifs. J'ai donc voulu un programme qui accepte aussi bien les cartes à 3, 4, 5 ou 6 trous, et qui guide le tissage passage par passage. La disposition de son écran s'inspire d'un logiciel apprécié des tisseurs, Guntram's Tabletweaving Thingy.",
                    "A tool to imagine the patterns was missing. So I wanted a program that works equally well with 3, 4, 5 or 6-hole cards, and that guides the weaving pick by pick. Its screen layout is inspired by a program weavers are fond of, Guntram's Tabletweaving Thingy."),
                lg.t("PGTP a été développé avec l'aide de Claude, l'IA d'Anthropic. Je le partage pour que chacun puisse l'essayer et m'aider à l'améliorer.",
                    "PGTP was developed with the help of Claude, Anthropic's AI. I am sharing it so that everyone can try it and help me improve it."),
            ] {
                ui.add_space(4.0);
                ui.label(t);
            }
            ui.add_space(4.0);
            ui.label("Norbert Trupiano");
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button(egui::RichText::new(lg.t("Proposer une amélioration", "Suggest an improvement")).strong()).on_hover_text(lg.t("Ouvre un formulaire dans le navigateur", "Opens a form in the browser")).clicked() {
                    ctx.open_url(egui::OpenUrl::new_tab(FORMULAIRE));
                }
                ui.hyperlink_to(lg.t("Page du projet", "Project page"), SITE);
            });
            ui.add_space(4.0);
            ui.weak(lg.t("Licence CC BY-NC-SA 4.0 : partage et modification permis en citant l'auteur, sans usage commercial.", "CC BY-NC-SA 4.0 licence: sharing and changes allowed with credit to the author, for non-commercial use."));
        });
    }

    fn aide(&self, ctx: &egui::Context) {
        let lg = self.langue;
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.set_max_width(720.0);
                ui.add_space(6.0);
                ui.heading(lg.programme());
                for (titre, t) in [
                    (lg.t("Écran de conception", "Design screen"), lg.t("Au centre, l'aperçu ; à droite, les passages, première ligne en bas ; en bas, l'enfilage ; à gauche, les couleurs et les outils. Avec « Choisir », un clic dans l'aperçu choisit une ligne. Avec AV, AR ou repos, il change la rotation, pour toute la ligne, un paquet ou une seule carte.", "The preview is in the centre; the picks are on the right, first row at the bottom; the threading is at the bottom; colours and tools are on the left. With “Select”, a click in the preview selects a row. With F, B or idle, it changes the turn, for the whole row, a pack or a single card.")),
                    (lg.t("Orientation des cartes", "Card orientation"), lg.t("Montez toutes les cartes avec le haut des chiffres gravés vers votre droite. Vus de ce côté, les trous se suivent dans le sens inverse des aiguilles d'une montre.", "Mount all cards with the top of the engraved numbers towards your right. Seen from that side, the holes follow each other anticlockwise.")),
                    (lg.t("Avant, arrière", "Forward, backward"), lg.t("AV : le haut de la carte s'éloigne de vous. AR : il revient vers vous. Un pas fait passer la carte d'un côté au suivant.", "F: the top of the card moves away from you. B: it comes back towards you. One step takes the card from one side to the next.")),
                    (lg.t("Enfilage S ou Z", "S or Z threading"), lg.t("Vue de dessus, une carte S penche comme « \\ », une carte Z comme « / ». Avec une carte S, tourner en avant donne des fils qui penchent comme « \\ ». Attention : certains livres nomment S et Z d'après le fil et non la carte, donc à l'inverse.", "Seen from above, an S card leans like “\\”, a Z card like “/”. With an S card, turning forward gives threads that lean like “\\”. Beware: some books name S and Z after the thread and not the card, so the other way round.")),
                    (lg.t("Trou en haut", "Hole on top"), lg.t("C'est le trou placé en haut au départ. S'il y en a deux à la même hauteur, c'est celui de votre côté.", "This is the hole placed on top at the start. If two are at the same height, it is the one on your side.")),
                    (lg.t("Paquets", "Packs"), lg.t("Donnez une lettre à chaque carte dans la grille d'enfilage, puis choisissez « Par paquets » pour tourner ensemble les cartes de même lettre.", "Give each card a letter in the threading grid, then choose “By pack” to turn the cards with the same letter together.")),
                    (lg.t("Demi-pas", "Half step"), lg.t("La carte passe de la position « sur un côté » à la position « sur la pointe ». Toutes les cartes doivent alors tourner ensemble d'un demi-pas, sinon la trame n'a plus de passage commun. Chacune peut quand même aller en avant ou en arrière.", "The card goes from the “on a side” position to the “on a point” position. All cards must then turn by half a step together, otherwise the weft no longer has a common path. Each one can still go forward or backward.")),
                    (lg.t("Foule", "Shed"), lg.t("Le programme prend d'habitude la plus grande ouverture. « Basse » et « haute » forcent un passage sous ou sur le centre quand il y a le choix. « Alternée » change à chaque passage, ce qui lie le fil d'âme.", "The program normally takes the widest opening. “Low” and “high” force a path below or above the centre when there is a choice. “Alternating” changes at every pick, which binds the core thread.")),
                    (lg.t("Aperçu", "Preview"), lg.t("Chaque carte est dessinée comme une cordelette dont on suit les fils sur leur hélice. Le début du tissage est en bas. Le tassement réel dépend de la grosseur des fils et de la tension : tissez un échantillon.", "Each card is drawn as a cord whose threads are followed along their helix. The start of the weaving is at the bottom. The real density depends on thread thickness and tension: weave a sample.")),
                ] {
                    ui.add_space(8.0);
                    ui.strong(titre);
                    ui.label(t);
                }
            });
        });
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let lg = self.langue;
        self.suivre(ctx);
        if ctx.input(|i| i.viewport().close_requested()) && !self.fermer && self.modifie() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.confirmer = Some(Action::Fermer);
        }
        self.barre(ctx);
        self.suivre(ctx);
        self.alertes(ctx);
        match self.onglet {
            Onglet::Conception => self.conception(ctx),
            Onglet::Tissage => self.tissage(ctx),
            Onglet::Aide => self.aide(ctx),
        }
        self.fenetre_a_propos(ctx);
        if let Some(a) = self.confirmer.clone() {
            egui::Window::new(lg.t("Motif non enregistré", "Unsaved pattern")).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                ui.label(lg.t("Les changements depuis le dernier enregistrement seront perdus.", "Changes since the last save will be lost."));
                ui.horizontal(|ui| {
                    if ui.button(lg.t("Enregistrer d'abord", "Save first")).clicked() && self.enregistrer(false) { self.confirmer = None; self.executer(a.clone(), ctx) }
                    if ui.button(lg.t("Continuer sans enregistrer", "Continue without saving")).clicked() { self.confirmer = None; self.executer(a.clone(), ctx) }
                    if ui.button(lg.t("Annuler", "Cancel")).clicked() { self.confirmer = None }
                });
            });
        }
        if self.motif != self.calcule || self.motif != self.stable { ctx.request_repaint(); }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1280.0, 780.0]).with_min_inner_size([900.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native("PGTP 1.1", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>) {
        let ecran = Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 780.0)));
        let _ = ctx.run(egui::RawInput { screen_rect: ecran, events, ..Default::default() }, |ctx| {
            app.suivre(ctx);
            app.conception(ctx);
        });
    }

    #[test]
    fn clic_sur_les_cartes_dessinees() {
        let ctx = egui::Context::default();
        let mut app = App::avec(Motif::nouveau(4, 4));
        for n in [5, 3, 6, 4] {
            let mut ecran = |events| {
                let r = Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 780.0)));
                ctx.run(egui::RawInput { screen_rect: r, events, ..Default::default() }, |ctx| { app.suivre(ctx); app.conception(ctx) }).shapes
            };
            for _ in 0..3 { ecran(vec![]); }
            let pos = ecran(vec![]).iter().find_map(|s| match &s.shape {
                egui::Shape::Path(t) if t.closed && t.points.len() == n && t.fill == Color32::WHITE => Some(s.shape.visual_bounding_rect().center()),
                _ => None,
            }).expect("carte non dessinée");
            ecran(vec![egui::Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                ecran(vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }]);
            }
            assert_eq!(app.motif.nb_trous, n);
            assert_eq!(app.motif.rayon_mm, rayon_conseille(n));
        }
    }

    #[test]
    fn a_propos_ouvre_le_formulaire() {
        let ctx = egui::Context::default();
        let mut app = App::avec(Motif::nouveau(5, 4));
        let mut ouverts = vec![];
        for nom in ["À propos", "Proposer une amélioration"] {
            let mut ecran = |events| {
                let r = Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 560.0)));
                let s = ctx.run(egui::RawInput { screen_rect: r, events, ..Default::default() }, |ctx| { app.barre(ctx); app.fenetre_a_propos(ctx) });
                ouverts.extend(s.platform_output.commands.into_iter().filter_map(|c| match c { egui::OutputCommand::OpenUrl(u) => Some(u.url), _ => None }));
                s.shapes
            };
            for _ in 0..3 { ecran(vec![]); }
            fn chercher(s: &egui::Shape, nom: &str) -> Option<Pos2> {
                match s {
                    egui::Shape::Text(t) if t.galley.text() == nom => Some(t.pos + vec2(5.0, 5.0)),
                    egui::Shape::Vec(v) => v.iter().find_map(|s| chercher(s, nom)),
                    _ => None,
                }
            }
            let pos = ecran(vec![]).iter().find_map(|s| chercher(&s.shape, nom)).expect(nom);
            assert!(pos.y < 550.0, "{nom} : hors de la plus petite fenêtre");
            ecran(vec![egui::Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                ecran(vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }]);
            }
        }
        assert!(app.a_propos);
        assert_eq!(ouverts, [FORMULAIRE]);
    }

    #[test]
    fn clic_sur_la_langue() {
        let dossier = std::env::temp_dir().join(format!("tissage_bouton_{}", std::process::id()));
        let ctx = egui::Context::default();
        let mut app = App::avec(Motif::nouveau(5, 4));
        app.reglages = Some(dossier.clone());
        for (choix, nom) in [(Langue::Anglais, "English"), (Langue::Francais, "Français")] {
            let mut barre = |events| {
                let ecran = Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 780.0)));
                ctx.run(egui::RawInput { screen_rect: ecran, events, ..Default::default() }, |ctx| app.barre(ctx)).shapes
            };
            for _ in 0..3 { barre(vec![]); }
            let pos = barre(vec![]).iter().find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == nom => Some(t.pos + vec2(5.0, 5.0)),
                _ => None,
            }).expect(nom);
            barre(vec![egui::Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                barre(vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }]);
            }
            assert_eq!(app.langue, choix);
            assert_eq!(Langue::lire(Some(&dossier)), choix, "mémorisé pour le prochain lancement");
        }
        std::fs::remove_dir_all(dossier).unwrap();
    }

    /// En anglais, aucun texte affiché ne doit rester en français.
    #[test]
    fn interface_en_anglais() {
        fn textes(s: &egui::Shape, v: &mut Vec<String>) {
            match s {
                egui::Shape::Text(t) => v.push(t.galley.text().into()),
                egui::Shape::Vec(l) => l.iter().for_each(|s| textes(s, v)),
                _ => {}
            }
        }
        let mut motif = Exemple::Paquets.creer(5, 8, true);
        motif.rangs[2].rot[0] = 0;
        motif.rangs[3].demi = true;
        motif.limite_torsion = 0.5;
        motif.nom = Exemple::Paquets.nom(Langue::Anglais).into();
        let mut app = App::avec(motif);
        (app.langue, app.outil) = (Langue::Anglais, Some(1));
        app.a_propos = true;
        let ctx = egui::Context::default();
        let mut vus = vec![];
        for (onglet, grille) in [(Onglet::Conception, false), (Onglet::Conception, true), (Onglet::Tissage, false), (Onglet::Aide, false)] {
            (app.onglet, app.grille) = (onglet, grille);
            for _ in 0..3 {
                let ecran = Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 1400.0)));
                let sortie = ctx.run(egui::RawInput { screen_rect: ecran, ..Default::default() }, |ctx| {
                    app.barre(ctx);
                    app.alertes(ctx);
                    app.fenetre_a_propos(ctx);
                    match onglet { Onglet::Conception => app.conception(ctx), Onglet::Tissage => app.tissage(ctx), Onglet::Aide => app.aide(ctx) }
                });
                sortie.shapes.iter().for_each(|s| textes(&s.shape, &mut vus));
            }
        }
        for attendu in ["Card threading", "Forward", "Pick done", "Card orientation", "Suggest an improvement", "PGTP 1.1 – Tablet Weaving Management Program"] { assert!(vus.iter().any(|t| t == attendu), "{attendu}"); }
        for t in vus.iter().filter(|t| *t != "Français") {
            let francais = t.contains(|c| "éèêàçùôîÉÀ«»".contains(c)) || t.contains(" : ")
                || t.split(|c: char| !c.is_alphabetic()).any(|m| ["carte", "cartes", "trou", "trous", "fil", "fils", "ligne", "toutes", "avant", "passage", "AV", "AR"].contains(&m));
            assert!(!francais, "texte français : {t}");
        }
    }

    /// Clique dans l'aperçu sur un passage et une carte donnés.
    fn cliquer(app: &mut App, ctx: &egui::Context, cible: (usize, usize)) {
        // Trouver une case quelconque en partant du bas, puis se décaler jusqu'à la cible.
        let mut pos = (20..48).rev().flat_map(|y| (27..90).map(move |x| pos2(x as f32 * 10.0, y as f32 * 10.0)))
            .find(|&pos| { image(app, ctx, vec![egui::Event::PointerMoved(pos)]); app.survol.is_some() })
            .expect("aperçu introuvable");
        let (q, c) = app.survol.unwrap();
        let sens = if app.faces == Faces::Envers { -1.0 } else { 1.0 };
        pos += vec2(sens * (cible.1 as f32 - c as f32) * app.zoom, (q as f32 - cible.0 as f32) * app.zoom * 0.62);
        image(app, ctx, vec![egui::Event::PointerMoved(pos)]);
        assert_eq!(app.survol, Some(cible));
        for pressed in [true, false] {
            image(app, ctx, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }]);
        }
        image(app, ctx, vec![]);
    }

    #[test]
    fn clic_dans_l_apercu() {
        for n in 3..=6 {
            for faces in [Faces::Endroit, Faces::Envers] {
                let ctx = egui::Context::default();
                let mut app = App::avec(Motif::nouveau(n, 4));
                app.faces = faces;
                let avant = app.motif.clone();
                for _ in 0..3 { image(&mut app, &ctx, vec![]); }
                cliquer(&mut app, &ctx, (2, 1));
                assert_eq!(app.rang, 2);
                assert!(app.motif == avant, "« Choisir » ne doit rien modifier");

                (app.outil, app.portee) = (Some(-1), Portee::Individuel);
                cliquer(&mut app, &ctx, (3, 1));
                assert_eq!(app.motif.rangs[3].rot, vec![1, -1, 1, 1], "{n} trous");
                app.portee = Portee::Ensemble;
                cliquer(&mut app, &ctx, (4, 0));
                assert_eq!(app.motif.rangs[4].rot, vec![-1; 4]);
                app.defaire();
                app.defaire();
                assert!(app.motif == avant, "chaque clic s'annule en une étape");
            }
        }
    }

    #[test]
    fn dossier_exemples_lisible() {
        let liste = lister_motifs(&Path::new(env!("CARGO_MANIFEST_DIR")).join("exemples"));
        assert!(liste.iter().any(|(nom, _)| nom == "pentagone losanges"));
        assert!(dossier_exemples().is_some());
        for (nom, f) in liste {
            let x: Fichier = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap_or_else(|e| panic!("{nom} : {e}"));
            assert!(x.format == "tissage_plaquettes" && x.version == 1, "{nom}");
            let mut m = x.motif.clone();
            m.normaliser();
            assert!(m == x.motif, "{nom} : motif à réparer");
            m.simuler();
        }
    }
}
