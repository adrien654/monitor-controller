//! La fenêtre : un accueil qui dit si tout va bien, et les réglages rangés par sujet, appliqués aussitôt.
use crate::liaison::{Connexion, Demande, Vue};
use crate::image::{self, Reglage, POINTS};
use crate::maj::{self, Maj};
use crate::reglages::{depot_depuis, Reglages, COULEURS, DEPOTS_MAX, IMAGE, MESSAGE, MODELES, PAGES, PAGES_GITHUB, PAGES_PROJET, PAGES_PC, TEXTE_MAX, TITRE_MAX, TRANSITIONS, VISITES};
use crate::temperatures::dixiemes;
use eframe::egui::*;
use crate::visites::{Ordre, Visites, CREER_CLE};
use crate::{ia, langue::{self, choisi}, ramener, FENETRE, QUITTER};
use std::sync::{atomic::Ordering::SeqCst, mpsc::Sender, Arc, Mutex};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::System::Registry::*;

// Gris neutres et un seul accent. Que des couleurs pleines : aucune transparence.
const FOND: Color32 = Color32::from_rgb(0x1B, 0x1C, 0x1E);
const MENU: Color32 = Color32::from_rgb(0x14, 0x15, 0x17);
const CARTE: Color32 = Color32::from_rgb(0x26, 0x28, 0x2B);
const RELIEF: Color32 = Color32::from_rgb(0x38, 0x3B, 0x3F);
const SURVOL: Color32 = Color32::from_rgb(0x48, 0x4C, 0x51);
const TEXTE: Color32 = Color32::from_rgb(0xF1, 0xF1, 0xEF);
const DOUX: Color32 = Color32::from_rgb(0xB4, 0xB6, 0xB9);
const ACCENT: Color32 = Color32::from_rgb(0x23, 0x82, 0x4A);
const ACCENT_CLAIR: Color32 = Color32::from_rgb(0x2B, 0x97, 0x58);
const INACTIF: Color32 = Color32::from_rgb(0x2E, 0x30, 0x33);
const TEXTE_INACTIF: Color32 = Color32::from_rgb(0x85, 0x88, 0x8C);
const VERT: Color32 = Color32::from_rgb(0x4C, 0xC4, 0x7D);
const ORANGE: Color32 = Color32::from_rgb(0xF0, 0xA0, 0x4B);
const DALLE: Color32 = Color32::from_rgb(0x07, 0x08, 0x0B);

#[derive(PartialEq, Clone, Copy)]
enum Onglet {
    Accueil,
    Affichage,
    Github,
    Assistants,
    Parametres,
}

struct Interface {
    vue: Arc<Mutex<Vue>>,
    tx: Sender<Demande>,
    tx_visites: Sender<Ordre>,
    cle: String,
    site: String,
    /// Lien GitHub en cours de saisie, et s'il a été refusé.
    lien: String,
    lien_refuse: bool,
    /// Image choisie, son réglage et sa conversion.
    photo: Option<(::image::DynamicImage, Reglage, Vec<u8>)>,
    apercu: Option<TextureHandle>,
    message_image: String,
    copie: Option<usize>,
    /// Réglages affichés, et numéro de ceux lus dans la carte.
    r: Option<(u32, Reglages)>,
    onglet: Onglet,
    dalle: Option<TextureHandle>,
    nom: String,
    passe: String,
    envoi_wifi: bool,
    confirmer: bool,
    demarrage: bool,
    essai_transition: bool,
    /// Vrai pendant le dessin des paramètres à risque.
    risque: bool,
    #[cfg(debug_assertions)]
    images: u32,
}

pub fn icone() -> IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../icone.png")).unwrap_or_default()
}

/// Ouvre la fenêtre et rend la main à sa fermeture.
pub fn ouvrir(vue: Arc<Mutex<Vue>>, tx: Sender<Demande>, tx_visites: Sender<Ordre>) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([980.0, if crate::essai("FANAL_GRAND").is_some() { 1900.0 } else { 700.0 }])
            .with_min_inner_size([900.0, 560.0])
            .with_active(crate::essai("FANAL_SIMU").is_none())
            .with_icon(icone()),
        ..Default::default()
    };
    eframe::run_native(
        "Monitor Controller",
        options,
        Box::new(move |cc| {
            habiller(&cc.egui_ctx);
            *FENETRE.lock().unwrap() = Some(cc.egui_ctx.clone());
            vue.lock().unwrap().fenetre = true;
            Ok(Box::new(Interface {
                vue,
                tx,
                tx_visites,
                cle: String::new(),
                site: String::new(),
                lien: String::new(),
                lien_refuse: false,
                photo: None,
                apercu: None,
                message_image: String::new(),
                copie: None,
                r: None,
                onglet: Onglet::Accueil,
                dalle: None,
                nom: String::new(),
                passe: String::new(),
                envoi_wifi: false,
                confirmer: false,
                demarrage: demarrage_actif(),
                essai_transition: false,
                risque: false,
                #[cfg(debug_assertions)]
                images: 0,
            }))
        }),
    )
}

fn habiller(ctx: &Context) {
    let mut polices = FontDefinitions::default();
    for (famille, nom, fichier) in [
        (FontFamily::Proportional, "texte", "segoeui.ttf"),
        (FontFamily::Name("gras".into()), "gras", "seguisb.ttf"),
    ] {
        let mut liste = polices.families[&FontFamily::Proportional].clone();
        if let Ok(octets) = std::fs::read(format!("C:\\Windows\\Fonts\\{fichier}")) {
            polices.font_data.insert(nom.into(), Arc::new(FontData::from_owned(octets)));
            liste.insert(0, nom.into());
        }
        polices.families.insert(famille, liste);
    }
    ctx.set_fonts(polices);
    ctx.set_theme(Theme::Dark);
    ctx.all_styles_mut(|s| {
        s.text_styles = [
            (TextStyle::Heading, FontId::new(17.0, FontFamily::Name("gras".into()))),
            (TextStyle::Body, FontId::proportional(14.5)),
            (TextStyle::Button, FontId::proportional(14.5)),
            (TextStyle::Small, FontId::proportional(12.5)),
            (TextStyle::Monospace, FontId::monospace(14.0)),
        ]
        .into();
        s.spacing.item_spacing = vec2(8.0, 8.0);
        s.spacing.button_padding = vec2(14.0, 7.0);
        s.spacing.interact_size.y = 28.0;
        s.spacing.icon_width = 18.0;
        s.spacing.icon_width_inner = 11.0;
        s.spacing.scroll = style::ScrollStyle::solid();
        s.animation_time = 0.0;
        let v = &mut s.visuals;
        v.panel_fill = FOND;
        v.window_fill = CARTE;
        v.window_shadow = Shadow::NONE;
        v.popup_shadow = Shadow::NONE;
        v.window_stroke = Stroke::NONE;
        v.extreme_bg_color = MENU;
        v.override_text_color = Some(TEXTE);
        v.weak_text_color = Some(DOUX);
        v.hyperlink_color = VERT;
        v.selection.bg_fill = ACCENT;
        v.selection.stroke = Stroke::new(1.0_f32, TEXTE);
        v.disabled_alpha = 1.0;
        for (w, fond) in [(&mut v.widgets.inactive, RELIEF), (&mut v.widgets.hovered, SURVOL), (&mut v.widgets.active, ACCENT), (&mut v.widgets.open, SURVOL), (&mut v.widgets.noninteractive, CARTE)] {
            w.corner_radius = CornerRadius::same(8);
            w.weak_bg_fill = fond;
            w.bg_fill = fond;
            w.bg_stroke = Stroke::NONE;
            w.expansion = 0.0;
        }
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, RELIEF);   // lignes de séparation
    });
}

const BLANC: Color32 = Color32::from_rgb(0xF2, 0xF6, 0xFF);

/// Nombre de lignes de la dalle choisie, couleur des 16 premières et des suivantes.
fn teintes(r: &Reglages) -> (usize, Color32, Color32) {
    let (_, h, b) = COULEURS[r.couleur as usize];
    let c = |c: [u8; 3]| Color32::from_rgb(c[0], c[1], c[2]);
    let lignes = MODELES[r.modele as usize].1;
    (lignes, if lignes == 32 { c(b) } else { c(h) }, c(b))
}

fn aide(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s).small().color(DOUX));
}

fn bloc(ui: &mut Ui, titre: &str, contenu: impl FnOnce(&mut Ui)) {
    Frame::new().fill(CARTE).corner_radius(14.0).inner_margin(Margin::symmetric(20, 16)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.heading(titre);
        ui.add_space(2.0);
        contenu(ui);
    });
    ui.add_space(6.0);
}

/// Aspect de ce qui ne peut pas servir pour l'instant : des couleurs éteintes, mais pleines.
fn eteindre(ui: &mut Ui) {
    let v = ui.visuals_mut();
    v.override_text_color = Some(TEXTE_INACTIF);
    v.selection.bg_fill = RELIEF;
    v.selection.stroke.color = TEXTE_INACTIF;
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        (w.weak_bg_fill, w.bg_fill) = (INACTIF, INACTIF);
    }
}

/// Un élément utilisable seulement si `actif`.
fn si(ui: &mut Ui, actif: bool, w: impl Widget) -> Response {
    ui.add_enabled_ui(actif, |ui| {
        if !actif { eteindre(ui); }
        ui.add(w)
    }).inner
}

/// L'action attendue sur un écran : un bouton de la couleur d'accent.
fn principal(ui: &mut Ui, actif: bool, texte: &str) -> Response {
    ui.add_enabled_ui(actif, |ui| {
        if ui.is_enabled() {
            let w = &mut ui.visuals_mut().widgets;
            (w.inactive.weak_bg_fill, w.hovered.weak_bg_fill, w.active.weak_bg_fill) = (ACCENT, ACCENT_CLAIR, ACCENT_CLAIR);
        } else {
            eteindre(ui);
        }
        ui.add(Button::new(RichText::new(texte).font(FontId::new(15.0, FontFamily::Name("gras".into())))).min_size(vec2(150.0, 36.0)))
    }).inner
}

/// Un choix parmi plusieurs : celui qui est pris est entièrement coloré.
fn choix<T: PartialEq>(ui: &mut Ui, valeur: &mut T, celui_ci: T, texte: &str) -> Response {
    let mut rep = ui.add(Button::new(texte).selected(*valeur == celui_ci));
    if rep.clicked() && *valeur != celui_ci {
        *valeur = celui_ci;
        rep.mark_changed();
    }
    rep
}

/// Curseur : une piste, sa partie remplie et un bouton plein. La valeur s'écrit à côté si elle a une unité.
fn curseur<N: emath::Numeric>(ui: &mut Ui, valeur: &mut N, limites: std::ops::RangeInclusive<N>, pas: f64, unite: Option<&str>) -> Response {
    let (min, max, avant) = (limites.start().to_f64(), limites.end().to_f64(), valeur.to_f64());
    let mut rep = ui.allocate_response(vec2(150.0, 24.0), Sense::click_and_drag());
    let piste = Rect::from_center_size(rep.rect.center(), vec2(134.0, 6.0));
    let mut v = avant;
    if let Some(p) = rep.interact_pointer_pos().filter(|_| rep.dragged() || rep.clicked()) {
        v = remap_clamp(p.x as f64, piste.left() as f64..=piste.right() as f64, min..=max);
    }
    if rep.has_focus() {
        ui.memory_mut(|m| m.set_focus_lock_filter(rep.id, EventFilter { horizontal_arrows: true, ..Default::default() }));
        let n = ui.input(|i| i.num_presses(Key::ArrowRight) as f64 - i.num_presses(Key::ArrowLeft) as f64);
        v += n * pas;
    }
    if v != avant {
        *valeur = N::from_f64((min + ((v - min) / pas).round() * pas).clamp(min, max));
    }
    let x = remap_clamp(valeur.to_f64(), min..=max, piste.left() as f64..=piste.right() as f64) as f32;
    let actif = ui.is_enabled();
    ui.painter().rect_filled(piste, 3.0, if actif { SURVOL } else { RELIEF });
    ui.painter().rect_filled(Rect::from_min_max(piste.min, pos2(x, piste.bottom())), 3.0, if actif { ACCENT } else { TEXTE_INACTIF });
    let vise = rep.hovered() || rep.dragged() || rep.has_focus();
    ui.painter().circle_filled(pos2(x, piste.center().y), 8.5, if !actif { TEXTE_INACTIF } else if vise { Color32::WHITE } else { DOUX });
    let lu = valeur.to_f64();
    rep.widget_info(|| WidgetInfo::slider(actif, lu, ""));
    if let Some(u) = unite {
        ui.add(DragValue::new(valeur).range(limites).speed(pas).suffix(u));
    }
    if valeur.to_f64() != avant { rep.mark_changed(); }
    rep
}

/// Interrupteur seul.
fn bascule(ui: &mut Ui, actif: &mut bool, nom: &str) -> Response {
    let (zone, mut rep) = ui.allocate_exact_size(vec2(44.0, 24.0), Sense::click());
    if rep.clicked() {
        *actif = !*actif;
        rep.mark_changed();
    }
    rep.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, ui.is_enabled(), *actif, nom));
    let vise = rep.hovered() || rep.has_focus();
    let (fond, bouton) = match (ui.is_enabled(), *actif) {
        (false, _) => (RELIEF, TEXTE_INACTIF),
        (_, true) => (if vise { ACCENT_CLAIR } else { ACCENT }, Color32::WHITE),
        _ => (if vise { TEXTE_INACTIF } else { SURVOL }, Color32::WHITE),
    };
    ui.painter().rect_filled(zone, 12.0, fond);
    let x = if *actif { zone.right() - 12.0 } else { zone.left() + 12.0 };
    ui.painter().circle_filled(pos2(x, zone.center().y), 8.5, bouton);
    rep.on_hover_cursor(CursorIcon::PointingHand)
}

/// Une ligne : le texte à gauche, son interrupteur à droite.
fn interrupteur(ui: &mut Ui, actif: &mut bool, texte: &str) -> Response {
    ui.horizontal(|ui| {
        ui.label(texte);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| bascule(ui, actif, texte)).inner
    }).inner
}

/// Une grande valeur et ce qu'elle mesure.
fn chiffre(ui: &mut Ui, valeur: String, quoi: &str) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.label(RichText::new(valeur).font(FontId::new(26.0, FontFamily::Name("gras".into()))));
        aide(ui, quoi);
    });
}

/// 12 345 plutôt que 12345.
fn milliers(n: u32) -> String {
    let s = n.to_string();
    s.bytes().enumerate().fold(String::new(), |mut r, (i, c)| {
        if i > 0 && (s.len() - i) % 3 == 0 { r.push('\u{202f}'); }
        r.push(c as char);
        r
    })
}

impl Interface {
    fn demander(&self, d: Demande) {
        let _ = self.tx.send(d);
    }

    fn panneau_dalle(&mut self, ui: &mut Ui, reliee: bool, allume: bool) {
        let image = self.vue.lock().unwrap().image.clone();
        let taille = vec2(384.0, 192.0);
        let (zone, _) = ui.allocate_exact_size(taille + vec2(24.0, 24.0), Sense::hover());
        ui.painter().rect_filled(zone, 10.0, DALLE);
        let dedans = Rect::from_center_size(zone.center(), taille);
        if let Some(o) = image.filter(|_| allume) {
            let (lignes, haut, bas) = self.r.as_ref().map_or((64, BLANC, BLANC), |r| teintes(&r.1));
            let i = ColorImage::new([128, 64], (0..64 * 128).map(|i| {
                let (x, y) = (i % 128, i / 128);
                if y >= lignes { return FOND; }
                if o[y / 8 * 128 + x] >> (y % 8) & 1 == 0 { DALLE } else if y < 16 { haut } else { bas }
            }).collect());
            match &mut self.dalle {
                Some(t) => t.set(i, TextureOptions::NEAREST),
                None => self.dalle = Some(ui.ctx().load_texture("dalle", i, TextureOptions::NEAREST)),
            }
            let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            ui.painter().image(self.dalle.as_ref().unwrap().id(), dedans, uv, Color32::WHITE);
        }
        let mot = if !reliee { t!("En attente de l'écran", "Waiting for the screen") } else if !allume { t!("Écran éteint", "Screen off") } else { "" };
        ui.painter().text(zone.center(), Align2::CENTER_CENTER, mot, TextStyle::Heading.resolve(ui.style()), TEXTE);
    }

    /// Ce qui va ou ne va pas : couleur, titre, explication.
    fn etat(&self) -> (Color32, String, String) {
        let (connexion, etat) = {
            let v = self.vue.lock().unwrap();
            (v.connexion.clone(), v.etat.clone())
        };
        // Carte simulée : un nom de port ordinaire, pour les captures de la documentation.
        let connexion = match connexion {
            Connexion::Reliee(p) if p.starts_with("simu:") => Connexion::Reliee("COM3".into()),
            c => c,
        };
        match &connexion {
            Connexion::Reliee(p) => match &etat.wifi {
                _ if !etat.ecran => (ORANGE, t!("Écran introuvable", "Screen not found").into(), t!("Vérifiez les fils SDA (D21) et SCL (D22).", "Check the SDA (D21) and SCL (D22) wires.").into()),
                None => (ORANGE, t!("Wi-Fi en attente", "Waiting for Wi-Fi").into(), t!("La carte se connecte. Si cela dure, vérifiez le réseau dans Paramètres.", "The board is connecting. If it takes long, check the network in Settings.").into()),
                Some(w) => {
                    let detail = tf!("Écran relié ({p}) et au Wi-Fi « {} ».", "Screen connected ({p}) and on Wi-Fi “{}”.", w.0);
                    if let Some(x) = etat.projets.iter().find(|x| x.code == 404) {
                        (ORANGE, t!("Projet introuvable", "Project not found").into(), tf!("« {} » n'existe pas sur GitHub, ou il est privé.", "“{}” does not exist on GitHub, or it is private.", x.depot))
                    } else if !etat.projets.is_empty() && etat.projets.iter().all(|x| x.code != 200) {
                        (ORANGE, t!("Lecture de GitHub…", "Reading GitHub…").into(), detail)
                    } else {
                        (VERT, t!("Tout fonctionne", "Everything works").into(), detail)
                    }
                }
            },
            Connexion::Recherche => (DOUX, t!("Aucun écran relié", "No screen connected").into(), t!("Branchez la carte en USB, avec un câble qui transmet les données.", "Plug the board in over USB, with a cable that carries data.").into()),
            Connexion::Occupe(p) => (ORANGE, tf!("Le port {p} est déjà utilisé", "Port {p} is already in use"), t!("Fermez l'autre programme qui utilise la carte.", "Close the other program that uses the board.").into()),
            Connexion::Ancienne(p) => (
                ORANGE,
                tf!("L'écran sur {p} doit être mis à jour", "The screen on {p} needs an update"),
                t!("Ouvrez l'onglet Paramètres, puis « Mettre à jour l'écran ».", "Open the Settings tab, then “Update the screen”.").into(),
            ),
            Connexion::Muette(p) => (
                ORANGE,
                tf!("La carte sur {p} ne répond pas", "The board on {p} does not answer"),
                t!("Si c'est bien celle de l'écran, installez son programme : voir le mode d'emploi.", "If this is the screen's board, install its firmware: see the instructions.").into(),
            ),
        }
    }

    fn accueil(&mut self, ui: &mut Ui, reliee: bool) {
        let (couleur, titre, detail) = self.etat();
        Frame::new().fill(CARTE).corner_radius(14.0).inner_margin(Margin::symmetric(20, 18)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (z, _) = ui.allocate_exact_size(vec2(22.0, 48.0), Sense::hover());
                ui.painter().circle_filled(z.center(), 9.0, couleur);
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.add_space(3.0);
                    ui.label(RichText::new(titre).font(FontId::new(22.0, FontFamily::Name("gras".into()))));
                    ui.label(RichText::new(detail).color(DOUX));
                });
            });
        });
        ui.add_space(6.0);
        let allume = self.r.as_ref().is_none_or(|r| r.1.allume);
        ui.vertical_centered(|ui| self.panneau_dalle(ui, reliee, allume));
        ui.add_space(8.0);
        if self.r.is_none() {
            return;
        }
        let (m, e, travail, signal) = {
            let v = self.vue.lock().unwrap();
            (v.mesures, v.etat.clone(), v.travail, ia::dernier_signal())
        };
        let r = &mut self.r.as_mut().unwrap().1;
        let mut aller = None;
        ui.add_enabled_ui(reliee, |ui| { if !reliee { eteindre(ui); } ui.columns(3, |c| {
            let carte = |ui: &mut Ui, titre: &str, actif: Option<&mut bool>, contenu: &mut dyn FnMut(&mut Ui)| -> bool {
                Frame::new().fill(CARTE).corner_radius(14.0).inner_margin(Margin::symmetric(18, 14)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.set_height(142.0);
                    let change = ui.horizontal(|ui| {
                        ui.heading(titre);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| actif.is_some_and(|a| bascule(ui, a, titre).changed())).inner
                    }).inner;
                    ui.add_space(4.0);
                    contenu(ui);
                    change
                }).inner
            };
            let n = |v: Option<u8>, unite: &str| v.map_or("–".to_owned(), |v| format!("{v}{unite}"));
            // Mon PC : les trois pages de performances d'un coup.
            let mut pc = PAGES_PC.iter().any(|&i| r.pages[i].0);
            if carte(&mut c[0], t!("Mon PC", "My PC"), Some(&mut pc), &mut |ui| {
                ui.horizontal(|ui| {
                    chiffre(ui, n(m.usage_cpu, "\u{202f}%"), &format!("CPU, {}", n(m.cpu, " °C")));
                    ui.add_space(14.0);
                    chiffre(ui, n(m.usage_gpu, "\u{202f}%"), &format!("GPU, {}", n(m.gpu, " °C")));
                });
                if ui.link(t!("Choisir les pages", "Choose the pages")).clicked() { aller = Some(Onglet::Affichage); }
            }) {
                PAGES_PC.iter().for_each(|&i| r.pages[i].0 = pc);
            }
            let mut projet = r.rythme > 0;
            let sans = r.depots.is_empty();
            if carte(&mut c[1], "GitHub", if sans { None } else { Some(&mut projet) }, &mut |ui| {
                if sans {
                    ui.label(t!("Suivez les étoiles et les téléchargements d'un projet.", "Follow the stars and downloads of a project."));
                    ui.add_space(4.0);
                    if principal(ui, true, t!("Ajouter un lien", "Add a link")).clicked() { aller = Some(Onglet::Github); }
                    return;
                }
                ui.horizontal(|ui| {
                    chiffre(ui, milliers(e.projets.iter().map(|p| p.etoiles).sum()), t!("étoiles", "stars"));
                    ui.add_space(14.0);
                    chiffre(ui, milliers(e.projets.iter().map(|p| p.total).sum()), t!("téléchargements", "downloads"));
                });
                let lien = if r.depots.len() > 1 { tf!("{} projets", "{} projects", r.depots.len()) } else { r.depots[0].clone() };
                if ui.link(lien).clicked() { aller = Some(Onglet::Github); }
            }) {
                r.rythme = if projet { 4 } else { 0 };
            }
            let mut bip = r.claude;
            if carte(&mut c[2], "Assistants", Some(&mut bip), &mut |ui| {
                let qui: Vec<&str> = (0..2).filter(|&q| travail[q] > 0).map(|q| ia::NOMS[q]).collect();
                ui.label(RichText::new(match qui.len() {
                    0 => t!("Personne ne travaille", "Nobody is working").to_owned(),
                    1 => tf!("{} travaille", "{} is working", qui[0]),
                    _ => t!("Claude et Codex travaillent", "Claude and Codex are working").to_owned(),
                }).font(FontId::new(16.0, FontFamily::Name("gras".into()))));
                if let Some(s) = &signal { aide(ui, s); }
                if ui.link(t!("Régler", "Adjust")).clicked() { aller = Some(Onglet::Assistants); }
            }) {
                r.claude = bip;
                r.travail = bip as u8;
            }
        }) });
        if let Some(o) = aller {
            self.onglet = o;
        }
    }

    fn onglet_pages(&mut self, ui: &mut Ui) {
        let sans_visites = self.vue.lock().unwrap().suivi.visites.is_none();
        let mut voir = None;
        let r = &mut self.r.as_mut().unwrap().1;
        let lignes = |ui: &mut Ui, r: &mut Reglages, liste: &[usize], voir: &mut Option<usize>| {
            for &i in liste {
                let vide = (i == MESSAGE && r.texte.is_empty()) || (i == VISITES && sans_visites) || (i != 1 && PAGES_GITHUB.contains(&i) && r.depots.is_empty());
                ui.horizontal(|ui| {
                    ui.label(choisi(PAGES[i]));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (active, secondes) = &mut r.pages[i];
                        bascule(ui, active, choisi(PAGES[i]));
                        si(ui, *active, DragValue::new(secondes).range(3..=60).suffix(" s")).on_hover_text(t!("Durée d'affichage", "Display time"));
                        if si(ui, !vide, Button::new(t!("Voir", "Show"))).on_disabled_hover_text(t!("Rien à montrer pour l'instant.", "Nothing to show yet.")).clicked() { *voir = Some(i); }
                    });
                });
            }
        };
        bloc(ui, t!("Pages du PC", "PC pages"), |ui| lignes(ui, r, &PAGES_PC, &mut voir));
        bloc(ui, t!("Autres pages", "Other pages"), |ui| {
            let mut montrer = r.rythme > 0;
            if interrupteur(ui, &mut montrer, t!("En montrer une de temps en temps", "Show one from time to time")).changed() {
                r.rythme = if montrer { 4 } else { 0 };
            }
            if montrer {
                ui.horizontal(|ui| {
                    ui.label(t!("Moins souvent", "Less often"));
                    let mut frequence = 21 - r.rythme;
                    if curseur(ui, &mut frequence, 1..=20, 1.0, None).changed() { r.rythme = 21 - frequence; }
                    ui.label(t!("Plus souvent", "More often"));
                });
                ui.separator();
                lignes(ui, r, &PAGES_PROJET, &mut voir);
            }
        });
        bloc(ui, t!("Votre message", "Your message"), |ui| {
            Grid::new("message").num_columns(2).spacing(vec2(12.0, 6.0)).show(ui, |ui| {
                ui.label(t!("Titre", "Title"));
                ui.add(TextEdit::singleline(&mut r.titre).char_limit(TITRE_MAX).hint_text("Message").desired_width(250.0));
                ui.end_row();
                ui.label(t!("Texte", "Text"));
                let avant = r.texte.is_empty();
                ui.add(TextEdit::singleline(&mut r.texte).char_limit(TEXTE_MAX).desired_width(250.0));
                if avant && !r.texte.is_empty() {
                    r.pages[MESSAGE].0 = true; // écrire un message, c'est vouloir le voir
                }
                ui.end_row();
            });
        });
        if let Some(i) = voir {
            self.demander(Demande::Montrer(i));
        }
    }

    fn onglet_ecran(&mut self, ui: &mut Ui) {
        let r = &mut self.r.as_mut().unwrap().1;
        bloc(ui, t!("Écran", "Screen"), |ui| {
            interrupteur(ui, &mut r.allume, t!("Allumé", "On"));
            ui.horizontal(|ui| {
                ui.label(t!("Luminosité", "Brightness"));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let mut pct = (r.luminosite as f32 / 2.55).round().max(1.0) as u8;
                    if ui.add_enabled_ui(r.allume, |ui| { if !ui.is_enabled() { eteindre(ui); } curseur(ui, &mut pct, 1..=100, 1.0, Some(" %")) }).inner.changed() {
                        r.luminosite = (pct as f32 * 2.55).round() as u8;
                    }
                });
            });
            interrupteur(ui, &mut r.retourne, t!("Monté à l'envers", "Mounted upside down"));
            ui.separator();
            ui.label(t!("Modèle", "Model"));
            ui.horizontal_wrapped(|ui| {
                for (i, (nom, _)) in MODELES.iter().enumerate() { choix(ui, &mut r.modele, i as u8, choisi(*nom)); }
            });
            if r.modele == 2 && r.couleur == 0 { r.couleur = 1; } // la petite dalle n'existe qu'en une couleur
            ui.label(t!("Couleur", "Colour"));
            ui.horizontal_wrapped(|ui| {
                for (i, (nom, _, _)) in COULEURS.iter().enumerate().skip((r.modele == 2) as usize) { choix(ui, &mut r.couleur, i as u8, choisi(*nom)); }
            });
        });
    }

    fn bloc_transitions(&mut self, ui: &mut Ui) {
        let r = &mut self.r.as_mut().unwrap().1;
        let mut essayer = false;
        bloc(ui, t!("Transitions et animations", "Transitions and animations"), |ui| {
            ui.horizontal_wrapped(|ui| {
                for (i, nom) in TRANSITIONS.iter().enumerate() {
                    essayer |= choix(ui, &mut r.transition, i as u8, choisi(*nom)).clicked();
                }
            });
            ui.add_enabled_ui(r.transition as usize != TRANSITIONS.len() - 1, |ui| {
                ui.horizontal(|ui| {
                    ui.label(t!("Durée", "Duration"));
                    let s = curseur(ui, &mut r.passage, 150..=1500, 50.0, Some(" ms"));
                    essayer |= s.drag_stopped() || s.clicked();
                    essayer |= ui.button(t!("Essayer", "Try")).clicked();
                });
            });
            ui.separator();
            interrupteur(ui, &mut r.reflets, t!("Reflet qui balaie les grands nombres", "Shine sweeping over large numbers"));
            interrupteur(ui, &mut r.vagues, t!("Titre du compteur qui ondule", "Wavy counter title"));
            interrupteur(ui, &mut r.poussieres, t!("Poussières de blocs en arrière-plan", "Block dust in the background"));
        });
        if essayer {
            // Une page différente à chaque essai, pour voir le passage de l'une à l'autre.
            self.essai_transition = !self.essai_transition;
            self.demander(Demande::Regler(self.r.as_ref().unwrap().1.clone()));
            let pc = self.vue.lock().unwrap().mesures.usage_cpu.is_some();
            self.demander(Demande::Montrer(match (pc, self.essai_transition) {
                (true, true) => 7,
                (true, false) => 6,
                (false, true) => 0,
                (false, false) => 1,
            }));
        }
    }

    fn bloc_origine(&mut self, ui: &mut Ui) {
        let mut remettre = false;
        bloc(ui, t!("Réglages d'origine", "Default settings"), |ui| {
            if !self.confirmer {
                self.confirmer = ui.button(t!("Remettre les réglages d'origine", "Restore the default settings")).clicked();
            } else {
                ui.label(t!("Votre message et tous vos choix seront effacés. Le Wi-Fi est conservé.", "Your message and all your choices will be erased. The Wi-Fi is kept."));
                ui.horizontal(|ui| {
                    remettre = ui.button(t!("Tout remettre", "Restore all")).clicked();
                    if remettre || ui.button(t!("Annuler", "Cancel")).clicked() {
                        self.confirmer = false;
                    }
                });
            }
        });
        if remettre {
            self.demander(Demande::Defaut);
        }
    }

    fn onglet_github(&mut self, ui: &mut Ui) {
        let mut lire = false;
        let mut essai = None;
        let etat = self.vue.lock().unwrap().etat.clone();
        let r = &mut self.r.as_mut().unwrap().1;
        bloc(ui, t!("Projets suivis", "Followed projects"), |ui| {
            let mut retirer = None;
            for (i, d) in r.depots.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(RichText::new(d).font(FontId::new(15.5, FontFamily::Name("gras".into()))));
                        let (texte, couleur) = match etat.projets.iter().find(|p| p.depot == *d) {
                            Some(p) if p.code == 301 => (t!("Ce projet a changé de nom : ajoutez son nouveau lien", "This project was renamed: add its new link").into(), ORANGE),
                            Some(p) if p.code == 200 || p.total + p.etoiles > 0 => (tf!("{} étoiles, {} téléchargements", "{} stars, {} downloads", milliers(p.etoiles), milliers(p.total)), DOUX),
                            Some(p) if p.code == 404 => (t!("Introuvable sur GitHub, ou privé", "Not found on GitHub, or private").into(), ORANGE),
                            Some(p) if p.code == 403 || p.code == 429 => (t!("GitHub demande d'attendre un peu", "GitHub asks to wait a little").into(), ORANGE),
                            _ => (t!("Lecture en cours…", "Reading…").into(), DOUX),
                        };
                        ui.label(RichText::new(texte).color(couleur));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button(t!("Retirer", "Remove")).clicked() { retirer = Some(i); }
                    });
                });
                ui.add_space(2.0);
            }
            if let Some(i) = retirer { r.depots.remove(i); }
            if r.depots.len() >= DEPOTS_MAX {
                ui.label(tf!("{DEPOTS_MAX} projets au plus.", "{DEPOTS_MAX} projects at most."));
                return;
            }
            if r.depots.is_empty() { ui.label(t!("Collez le lien d'un projet public :", "Paste the link of a public project:")); }
            ui.horizontal(|ui| {
                let champ = ui.add(TextEdit::singleline(&mut self.lien).hint_text("https://github.com/…/…").margin(Margin::symmetric(10, 9)).desired_width(340.0));
                if champ.changed() { self.lien_refuse = false; }
                let entree = champ.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                if (principal(ui, !self.lien.trim().is_empty(), t!("Ajouter", "Add")).clicked() || entree) && !self.lien.trim().is_empty() {
                    match depot_depuis(&self.lien) {
                        Some(d) => {
                            if !r.depots.iter().any(|x| x.eq_ignore_ascii_case(&d)) { r.depots.push(d); }
                            self.lien.clear();
                        }
                        None => self.lien_refuse = true,
                    }
                }
            });
            if self.lien_refuse {
                ui.label(RichText::new(t!("Ce lien ne mène pas à un projet GitHub.", "This link does not lead to a GitHub project.")).color(ORANGE));
            }
        });
        bloc(ui, t!("Actualisation", "Refresh"), |ui| {
            ui.horizontal(|ui| {
                ui.label(t!("Automatique, toutes les", "Automatic, every"));
                curseur(ui, &mut r.intervalle, 3..=60, 1.0, Some(" min"));
            });
            lire = ui.button(t!("Actualiser maintenant", "Refresh now")).clicked();
        });
        bloc(ui, t!("Objectif", "Goal"), |ui| {
            let mut perso = r.objectif > 0;
            if interrupteur(ui, &mut perso, t!("Choisir mon objectif", "Set my own goal")).changed() {
                r.objectif = if perso { 1000 } else { 0 };
            }
            if perso {
                ui.add(DragValue::new(&mut r.objectif).range(1..=100_000_000).speed(5).suffix(t!(" téléchargements", " downloads")));
            }
        });
        bloc(ui, t!("Bonnes nouvelles", "Good news"), |ui| {
            interrupteur(ui, &mut r.fete, t!("Fêter les nouveaux téléchargements et les nouvelles étoiles", "Celebrate new downloads and new stars"));
            interrupteur(ui, &mut r.paliers, t!("Feu d'artifice quand un palier est franchi", "Fireworks when a milestone is reached"));
            ui.horizontal(|ui| {
                ui.label(t!("Essayer :", "Try:"));
                if ui.button(t!("Une étoile", "A star")).clicked() { essai = Some(Demande::Etoile); }
                if ui.button(t!("Un téléchargement", "A download")).clicked() { essai = Some(Demande::Fete); }
            });
        });
        if let Some(e) = essai {
            let _ = self.tx.send(e);
        }
        if lire {
            self.demander(Demande::Actualiser);
        }
    }

    fn onglet_assistants(&mut self, ui: &mut Ui) {
        let r = &mut self.r.as_mut().unwrap().1;
        let mut essai = None;
        let (travail, logos) = {
            let v = self.vue.lock().unwrap();
            (v.travail, [0, 1].map(|i| (v.logos[i].is_some(), v.persos[i].is_some())))
        };
        bloc(ui, t!("Réactions à vos assistants", "Reactions to your assistants"), |ui| {
            interrupteur(ui, &mut r.claude, t!("Montrer quand l'un d'eux a fini, ou attend votre accord", "Show when one of them is done, or waits for your approval"));
            ui.horizontal(|ui| {
                ui.label(t!("Quand il travaille :", "While it works:"));
                for (n, nom) in [(0, t!("Jamais", "Never")), (1, t!("Par moments", "At times")), (2, t!("En continu", "All the time"))] {
                    choix(ui, &mut r.travail, n, nom);
                }
            });
        });
        for q in 0..2u8 {
            let i = q as usize;
            bloc(ui, ["Claude Code", "Codex"][i], |ui| {
                ui.label(match (travail[i], logos[i]) {
                    (0, (true, true)) => t!("Son personnage et son icône s'affichent sur l'écran.", "Its character and icon show on the screen.").to_owned(),
                    (0, (false, true)) => t!("Son personnage s'affiche sur l'écran.", "Its character shows on the screen.").to_owned(),
                    (0, (true, false)) => t!("Installé sur ce PC : son icône s'affiche à côté de Bip.", "Installed on this PC: its icon shows next to Bip.").to_owned(),
                    (0, _) => t!("Icône introuvable sur ce PC : Bip s'affiche seul.", "Icon not found on this PC: Bip shows alone.").to_owned(),
                    (1, _) => t!("Une session travaille en ce moment.", "One session is working right now.").to_owned(),
                    (n, _) => tf!("{n} sessions travaillent en ce moment.", "{n} sessions are working right now."),
                });
                ui.horizontal(|ui| {
                    ui.label(t!("Essayer :", "Try:"));
                    for (n, nom) in [(1, t!("Il a fini", "It is done")), (2, t!("Il attend", "It is waiting")), (3, t!("Il travaille", "It is working"))] {
                        if si(ui, n == 3 || r.claude, Button::new(nom)).clicked() { essai = Some((q, n)); }
                    }
                });
                if ui.button(t!("Copier le réglage à ajouter", "Copy the setting to add")).on_hover_text(t!("À coller dans les réglages de l'assistant, pour qu'il prévienne l'écran.", "To paste into the assistant's settings, so that it tells the screen.")).clicked() {
                    ui.ctx().copy_text(ia::reglage(i));
                    self.copie = Some(i);
                }
                if self.copie == Some(i) {
                    ui.label(RichText::new(tf!("Copié. Ajoutez-le à {}, sans remplacer ce qui s'y trouve déjà.", "Copied. Add it to {}, without replacing what is already there.", ["%USERPROFILE%\\.claude\\settings.json", "%USERPROFILE%\\.codex\\hooks.json"][i])).color(VERT));
                }
            });
        }
        if let Some((q, n)) = essai {
            self.demander(Demande::Ia(q, n));
        }
    }

    fn bloc_image(&mut self, ui: &mut Ui) {
        let mut envoyer = None;
        let palette = self.r.as_ref().map_or((64, BLANC, BLANC), |r| teintes(&r.1));
        bloc(ui, t!("Mon image", "My picture"), |ui| {
            ui.horizontal(|ui| {
                if ui.button(t!("Choisir une image…", "Choose a picture…")).clicked() {
                    if let Some(f) = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp", "gif"]).pick_file() {
                        match ::image::open(&f) {
                            Ok(i) => {
                                let i = i.thumbnail(1024, 1024);
                                let g = Reglage::default();
                                let o = image::convertir(&i, &g);
                                (self.photo, self.message_image) = (Some((i, g, o)), String::new());
                            }
                            Err(_) => self.message_image = t!("Cette image ne peut pas être lue.", "This picture cannot be read.").into(),
                        }
                    }
                }
                if ui.button(t!("Retirer de l'écran", "Remove from the screen")).clicked() {
                    envoyer = Some(None);
                    self.message_image = t!("Image retirée.", "Picture removed.").into();
                }
            });
            if let Some((i, g, o)) = &mut self.photo {
                let avant = g.clone();
                ui.horizontal(|ui| {
                    let pixels = (0..64 * POINTS).map(|k| {
                        let (x, y) = (k % POINTS, k / POINTS);
                        if !image::allume(o, x, y + 32) { DALLE } else if y < 16 { palette.1 } else { palette.2 }
                    }).collect();
                    let c = ColorImage::new([POINTS, 64], pixels);
                    match &mut self.apercu {
                        Some(t) => t.set(c, TextureOptions::NEAREST),
                        None => self.apercu = Some(ui.ctx().load_texture("apercu", c, TextureOptions::NEAREST)),
                    }
                    ui.image((self.apercu.as_ref().unwrap().id(), vec2(256.0, 128.0)));
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| { curseur(ui, &mut g.clarte, 0.3..=3.0, 0.05, None); ui.label(t!("Clarté", "Lightness")); });
                        ui.horizontal(|ui| { curseur(ui, &mut g.details, 0.0..=1.0, 0.05, None); ui.label(t!("Détails", "Detail")); });
                        ui.horizontal(|ui| { bascule(ui, &mut g.inverser, t!("Inverser", "Invert")); ui.label(t!("Inverser", "Invert")); });
                        if ui.button(t!("Envoyer à l'écran", "Send to the screen")).clicked() {
                            envoyer = Some(Some(o.clone()));
                            self.message_image = t!("Envoyée.", "Sent.").into();
                        }
                    });
                });
                if *g != avant { *o = image::convertir(i, g); }
            }
            if !self.message_image.is_empty() { ui.label(RichText::new(&self.message_image).color(VERT)); }
        });
        if let Some(i) = envoyer {
            let montrer = i.is_some();
            self.demander(Demande::Image(i));
            if montrer {
                self.r.as_mut().unwrap().1.pages[IMAGE].0 = true;
                self.demander(Demande::Montrer(IMAGE));
            }
        }
    }

    fn onglet_parametres(&mut self, ui: &mut Ui, reliee: bool) {
        let (maj, maj_carte, version, connexion) = {
            let v = self.vue.lock().unwrap();
            (v.maj.clone(), v.maj_carte.clone(), v.etat.version.clone(), v.connexion.clone())
        };
        bloc(ui, "Langue / Language", |ui| {
            ui.horizontal(|ui| {
                for (anglais, nom) in [(false, "Français"), (true, "English")] {
                    if ui.add(Button::new(nom).selected(langue::en() == anglais)).clicked() {
                        langue::choisir(anglais);
                        if let Some(r) = &mut self.r { r.1.langue = anglais as u8; }
                    }
                }
            });
        });
        let mut faire = None;
        bloc(ui, t!("Mise à jour de l'appli", "App update"), |ui| {
            ui.label(format!("Version {}", maj::VERSION));
            let occupe = matches!(maj, Maj::Recherche | Maj::Telechargement(_));
            match &maj {
                Maj::Disponible(n) => {
                    ui.label(RichText::new(tf!("La version {} est disponible.", "Version {} is available.", n.version)).color(VERT));
                    if principal(ui, true, t!("Installer et relancer", "Install and restart")).clicked() { faire = Some(Some(n.clone())); }
                }
                Maj::AJour => { ui.label(RichText::new(t!("Vous avez la dernière version.", "You have the latest version.")).color(VERT)); }
                Maj::Recherche => { ui.label(t!("Recherche…", "Searching…")); }
                Maj::Telechargement(n) => { ui.add(ProgressBar::new(*n as f32 / 100.0).text(format!("{n} %"))); }
                Maj::Erreur(e) => { ui.label(RichText::new(tf!("Impossible : {e}.", "Failed: {e}.")).color(ORANGE)); }
                Maj::Rien => {}
            }
            if !matches!(maj, Maj::Disponible(_)) && principal(ui, !occupe, t!("Rechercher une mise à jour", "Check for updates")).clicked() { faire = Some(None); }
        });
        let ancienne = matches!(connexion, Connexion::Ancienne(_));
        bloc(ui, t!("Mise à jour de l'écran", "Screen update"), |ui| {
            let a_jour = !ancienne && version == maj::version_carte();
            ui.label(match (reliee || ancienne, version.is_empty()) {
                (false, _) => t!("Écran non relié.", "Screen not connected.").into(),
                (_, true) => tf!("Cette appli contient la version {}.", "This app contains version {}.", maj::version_carte()),
                _ => tf!("Version de l'écran : {version}. Cette appli contient la {}.", "Screen version: {version}. This app contains {}.", maj::version_carte()),
            });
            match &maj_carte {
                Some(Ok(n)) if *n < 100 => { ui.add(ProgressBar::new(*n as f32 / 100.0).text(tf!("{n} %, ne débranchez pas", "{n} %, do not unplug"))); return; }
                Some(Ok(_)) => { ui.label(RichText::new(t!("Écran mis à jour, il redémarre.", "Screen updated, it is restarting.")).color(VERT)); }
                Some(Err(e)) => { ui.label(RichText::new(tf!("Échec : {e}. L'écran garde son programme actuel.", "Failed: {e}. The screen keeps its current firmware.")).color(ORANGE)); }
                None => {}
            }
            if si(ui, reliee || ancienne, Button::new(if a_jour { t!("Réinstaller", "Reinstall") } else { t!("Mettre à jour l'écran", "Update the screen") })).clicked() {
                let _ = self.tx.send(Demande::MajCarte);
            }
        });
        if let Some(n) = faire {
            let vue = self.vue.clone();
            let ctx = ui.ctx().clone();
            std::thread::spawn(move || {
                let noter = |m: Maj| { vue.lock().unwrap().maj = m; ctx.request_repaint(); };
                match n {
                    None => { noter(Maj::Recherche); noter(maj::chercher()); }
                    Some(n) => match maj::installer(&n, &mut |p| noter(Maj::Telechargement(p))) {
                        Ok(()) => { QUITTER.store(true, SeqCst); ctx.request_repaint(); }
                        Err(e) => noter(Maj::Erreur(e)),
                    },
                }
            });
        }
    }

    fn onglet_visites(&mut self, ui: &mut Ui) {
        let s = self.vue.lock().unwrap().suivi.clone();
        let mut ordre = None;
        bloc(ui, &if s.site.is_empty() { t!("Visites du site", "Site visits").to_owned() } else { tf!("Visites de {}", "Visits of {}", s.site) }, |ui| {
            match &s.visites {
                Some(Visites { total, jours, .. }) => {
                    ui.heading(RichText::new(tf!("{total} visites", "{total} visits")).color(VERT));
                    ui.label(tf!("{} aujourd'hui, {} en 30 jours.", "{} today, {} in 30 days.", jours[jours.len() - 1], jours.iter().sum::<u32>()));
                }
                None if s.en_cours => { ui.label(t!("Lecture des statistiques…", "Reading the analytics…")); }
                None if s.cle && s.erreur.is_none() => { ui.label(t!("Cloudflare n'a encore compté aucune visite.", "Cloudflare has not counted any visit yet.")); }
                None => { ui.label(t!("Cloudflare n'est pas encore relié.", "Cloudflare is not connected yet.")); }
            }
            if let Some(e) = &s.erreur {
                ui.label(RichText::new(tf!("Dernière lecture : {e}.", "Last reading: {e}.")).color(ORANGE));
            }
            if s.cle && si(ui, !s.en_cours, Button::new(t!("Lire maintenant", "Read now"))).clicked() {
                ordre = Some(Ordre::Lire);
            }
        });
        bloc(ui, t!("Clé Cloudflare", "Cloudflare key"), |ui| {
            if s.cle {
                ui.label(t!("Une clé est enregistrée sur ce PC, chiffrée par Windows.", "A key is stored on this PC, encrypted by Windows."));
                if ui.button(t!("Oublier la clé", "Forget the key")).clicked() {
                    ordre = Some(Ordre::Oublier);
                }
                return;
            }
            ui.label(t!("1. Ouvrez la page, déjà remplie : lecture seule de « Analytics » et « Zone ».", "1. Open the page, already filled in: read-only “Analytics” and “Zone”."));
            if ui.button(t!("Créer la clé sur Cloudflare", "Create the key on Cloudflare")).clicked() {
                let _ = std::process::Command::new("explorer.exe").arg(CREER_CLE).spawn();
            }
            ui.label(t!("2. Continuez jusqu'à « Create Token », puis copiez la clé affichée.", "2. Go on until “Create Token”, then copy the key shown."));
            ui.label(t!("3. Indiquez votre site, puis collez la clé :", "3. Enter your site, then paste the key:"));
            ui.add(TextEdit::singleline(&mut self.site).hint_text(t!("exemple.com", "example.com")).desired_width(300.0));
            ui.horizontal(|ui| {
                ui.add(TextEdit::singleline(&mut self.cle).password(true).desired_width(300.0));
                if si(ui, self.cle.trim().len() >= 20 && crate::visites::site_valable(&self.site).is_some(), Button::new(t!("Relier", "Connect"))).clicked() {
                    ordre = Some(Ordre::Cle(std::mem::take(&mut self.cle), self.site.clone()));
                }
            });
        });
        if let Some(o) = ordre {
            let _ = self.tx_visites.send(o);
        }
    }

    fn onglet_pc(&mut self, ui: &mut Ui) {
        let m = self.vue.lock().unwrap().mesures;
        bloc(ui, t!("Mesures du PC", "PC readings"), |ui| {
            let nombre = |v: Option<u32>, unite: &str| v.map_or(t!("inconnu", "unknown").into(), |v| format!("{v} {unite}"));
            let go = |v: Option<(u64, u64)>| {
                v.map_or(t!("inconnue", "unknown").into(), |(u, t)| tf!("{},{} Go sur {}", "{}.{} of {} GB", dixiemes(u) / 10, dixiemes(u) % 10, (dixiemes(t) + 5) / 10))
            };
            Grid::new("mesures").num_columns(4).spacing(vec2(22.0, 6.0)).show(ui, |ui| {
                for t in ["", t!("Charge", "Load"), t!("Température", "Temperature"), t!("Mémoire", "Memory")] {
                    aide(ui, t);
                }
                ui.end_row();
                for (nom, u, t, o) in [("CPU", m.usage_cpu, m.cpu, m.ram), ("GPU", m.usage_gpu, m.gpu, m.vram)] {
                    ui.label(nom);
                    ui.label(nombre(u.map(u32::from), "%"));
                    ui.label(RichText::new(nombre(t.map(u32::from), "°C")).color(if t.is_some() { TEXTE } else { ORANGE }));
                    ui.label(go(o));
                    ui.end_row();
                }
            });
            if m.watts.is_some() || m.ventilo.is_some() {
                aide(ui, &tf!("Carte graphique : {}, ventilateur à {}.", "Graphics card: {}, fan at {}.", nombre(m.watts, "W"), nombre(m.ventilo, "%")));
            }
            match m.source {
                Some(_) => {}
                None => {
                    ui.label(t!("Windows ne donne pas la vraie température du processeur : l'écran l'indique « non lue ».", "Windows does not give the real CPU temperature: the screen shows “n/a”."));
                    ui.label(t!("Lancez LibreHardwareMonitor avec son serveur web (menu Options, port 8085), ou Core Temp.", "Run LibreHardwareMonitor with its web server (Options menu, port 8085), or Core Temp."));
                }
            }
        });
        let r = &mut self.r.as_mut().unwrap().1;
        bloc(ui, t!("Alerte de température", "Temperature alert"), |ui| {
            interrupteur(ui, &mut r.alerte, t!("Prévenir quand ça chauffe trop", "Warn when it gets too hot"));
            ui.horizontal(|ui| ui.add_enabled_ui(r.alerte, |ui| { if !ui.is_enabled() { eteindre(ui); } curseur(ui, &mut r.seuil, 50..=110, 1.0, Some(" °C")) }));
        });
        bloc(ui, t!("En arrière-plan", "In the background"), |ui| {
            if interrupteur(ui, &mut self.demarrage, t!("Démarrer avec Windows", "Start with Windows")).changed() && !regler_demarrage(self.demarrage) {
                self.demarrage = demarrage_actif();
            }
        });
    }

    fn onglet_wifi(&mut self, ui: &mut Ui) {
        let (wifi, resultat) = {
            let mut v = self.vue.lock().unwrap();
            (v.etat.wifi.clone(), v.wifi.take())
        };
        if let Some(x) = resultat {
            self.envoi_wifi = false;
            let texte = match x {
                Ok(()) => t!("Enregistré. L'écran redémarre et se connecte.", "Saved. The screen restarts and connects.").to_owned(),
                Err(e) => tf!("La carte a refusé : {e}.", "The board refused: {e}."),
            };
            ui.data_mut(|d| d.insert_temp(Id::new("wifi"), texte));
        }
        if !self.risque { bloc(ui, t!("Réseau actuel", "Current network"), |ui| match &wifi {
            Some((nom, force)) => {
                let qualite = match force {
                    -60.. => t!("bon signal", "good signal"),
                    -75..=-61 => t!("signal moyen", "fair signal"),
                    _ => t!("signal faible, rapprochez la carte d'une vitre du boîtier", "weak signal, move the board closer to a glass side of the case"),
                };
                ui.label(format!("{nom} : {qualite} ({force} dBm)"));
            }
            None => {
                ui.label(t!("La carte n'est pas connectée.", "The board is not connected."));
            }
        }); }
        if wifi.is_some() != self.risque { return; }
        let mut envoyer = false;
        bloc(ui, t!("Changer de réseau", "Change network"), |ui| {
            Grid::new("wifi").num_columns(2).spacing(vec2(12.0, 6.0)).show(ui, |ui| {
                ui.label(t!("Nom du réseau", "Network name"));
                ui.add(TextEdit::singleline(&mut self.nom).desired_width(250.0));
                ui.end_row();
                ui.label(t!("Mot de passe", "Password"));
                ui.add(TextEdit::singleline(&mut self.passe).password(true).desired_width(250.0));
                ui.end_row();
            });
            let valable = (1..=32).contains(&self.nom.len()) && (8..=63).contains(&self.passe.len()) && !self.envoi_wifi;
            envoyer = si(ui, valable, Button::new(t!("Connecter l'écran", "Connect the screen"))).on_disabled_hover_text(t!("Mot de passe : 8 à 63 caractères.", "Password: 8 to 63 characters.")).clicked();
            if let Some(t) = ui.data(|d| d.get_temp::<String>(Id::new("wifi"))) {
                ui.label(RichText::new(t).color(VERT));
            }
        });
        if envoyer {
            self.envoi_wifi = true;
            ui.data_mut(|d| d.remove::<String>(Id::new("wifi")));
            let passe = std::mem::take(&mut self.passe);
            self.demander(Demande::Wifi(self.nom.clone(), passe));
        }
    }
}

impl eframe::App for Interface {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        if QUITTER.load(SeqCst) {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else if ramener() {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
        }
        let (lus, reliee) = {
            let v = self.vue.lock().unwrap();
            (v.reglages.clone(), matches!(v.connexion, Connexion::Reliee(_)))
        };
        if let Some(l) = lus {
            if self.r.as_ref().is_none_or(|r| r.0 != l.0) {
                self.r = Some(l);
            }
        }
        if !reliee {
            self.envoi_wifi = false;
        }
        SidePanel::left("menu").exact_width(196.0).resizable(false).show_separator_line(false).frame(Frame::new().fill(MENU).inner_margin(Margin::symmetric(14, 18))).show(ctx, |ui| {
            for (o, nom) in [(Onglet::Accueil, t!("Accueil", "Home")), (Onglet::Affichage, t!("Affichage", "Display")), (Onglet::Github, "GitHub"), (Onglet::Assistants, "Assistants"), (Onglet::Parametres, t!("Paramètres", "Settings"))] {
                let ici = self.onglet == o;
                let (zone, rep) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::click());
                rep.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, ici, nom));
                if ici || rep.hovered() || rep.has_focus() {
                    ui.painter().rect_filled(zone, 8.0, if ici { ACCENT } else { RELIEF });
                }
                let police = FontId::new(15.5, if ici { FontFamily::Name("gras".into()) } else { FontFamily::Proportional });
                ui.painter().text(zone.left_center() + vec2(16.0, 0.0), Align2::LEFT_CENTER, nom, police, TEXTE);
                if rep.on_hover_cursor(CursorIcon::PointingHand).clicked() { self.onglet = o; }
            }
            ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                if ui.button(t!("Quitter", "Quit")).clicked() {
                    QUITTER.store(true, SeqCst);
                    ui.ctx().request_repaint();
                }
            });
        });
        CentralPanel::default().frame(Frame::new().fill(FOND).inner_margin(Margin::symmetric(24, 20))).show(ctx, |ui| {
            let avant = self.r.clone();
            let mut defilement = ScrollArea::vertical().id_salt(self.onglet as u8).auto_shrink(false);
            if let Some(n) = crate::essai("FANAL_BAS").and_then(|n| n.to_str()?.parse().ok()) { defilement = defilement.vertical_scroll_offset(n); }
            defilement.show(ui, |ui| {
                if self.onglet == Onglet::Accueil {
                    self.accueil(ui, reliee);
                    return;
                }
                if self.onglet == Onglet::Parametres {
                    self.onglet_parametres(ui, reliee);
                }
                if self.r.is_none() {
                    ui.label(RichText::new(t!("Les autres réglages apparaîtront dès que l'écran sera relié.", "The other settings will appear once the screen is connected.")).color(DOUX));
                    return;
                }
                ui.add_enabled_ui(reliee, |ui| { if !reliee { eteindre(ui); } match self.onglet {
                    Onglet::Affichage => {
                        self.onglet_ecran(ui);
                        self.onglet_pages(ui);
                        self.bloc_image(ui);
                        self.bloc_transitions(ui);
                    }
                    Onglet::Github => self.onglet_github(ui),
                    Onglet::Assistants => self.onglet_assistants(ui),
                    _ => {
                        self.onglet_wifi(ui);
                        self.onglet_pc(ui);
                        self.onglet_visites(ui);
                        // Le seul menu replié : ce qui peut couper l'écran ou effacer des réglages.
                        CollapsingHeader::new(RichText::new(t!("Paramètres à risque", "Risky settings")).font(FontId::new(17.0, FontFamily::Name("gras".into())))).id_salt("risque").default_open(crate::essai("FANAL_CAPTURE").is_some()).show_unindented(ui, |ui| {
                            self.risque = true;
                            self.onglet_wifi(ui);
                            self.bloc_origine(ui);
                            self.risque = false;
                        });
                    }
                } });
                if !reliee {
                    aide(ui, t!("Écran non relié : les réglages sont en attente.", "Screen not connected: the settings are on hold."));
                }
            });
            if self.r != avant {
                self.demander(Demande::Regler(self.r.as_ref().unwrap().1.clone()));
            }
        });
        #[cfg(debug_assertions)]
        self.capturer(ctx);
    }
}

// ---------- Démarrage avec Windows ----------

const CLE: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const NOM: PCWSTR = w!("Monitor Controller");

fn demarrage_actif() -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, CLE, NOM, RRF_RT_REG_SZ, None, None, None) }.is_ok()
}

fn regler_demarrage(actif: bool) -> bool {
    if !actif {
        return unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, CLE, NOM) }.is_ok();
    }
    let Ok(exe) = std::env::current_exe() else { return false };
    let commande = HSTRING::from(format!("\"{}\" --discret", exe.display()));
    let octets = (commande.len() as u32 + 1) * 2;
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, CLE, NOM, REG_SZ.0, Some(commande.as_ptr() as *const _), octets) }.is_ok()
}

/// Essais seulement : FANAL_CAPTURE=dossier enregistre chaque onglet puis ferme la fenêtre.
#[cfg(debug_assertions)]
impl Interface {
    fn capturer(&mut self, ctx: &Context) {
        let Some(dossier) = std::env::var_os("FANAL_CAPTURE") else { return };
        const ONGLETS: [Onglet; 5] = [Onglet::Github, Onglet::Affichage, Onglet::Assistants, Onglet::Parametres, Onglet::Accueil];
        self.images += 1;
        ctx.request_repaint();
        let n = (self.images / 60) as usize;
        if self.images == 61 && self.r.is_some() {
            let r = &mut self.r.as_mut().unwrap().1;
            (r.titre, r.texte, r.pages[MESSAGE].0) = ("Info".into(), "Ça marche très bien !".into(), true);
            let r = r.clone();
            self.demander(Demande::Regler(r));
        }
        if n >= 1 && n <= 5 {
            self.onglet = ONGLETS[n - 1];
            if self.images % 60 == 50 {
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()));
            }
        }
        if n == 2 && self.images % 60 == 0 {
            self.demander(Demande::Montrer(7));
        }
        ctx.input(|i| {
            for e in &i.raw.events {
                if let Event::Screenshot { image, .. } = e {
                    let octets: Vec<u8> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
                    let nom = format!("{}-{}x{}.rgba", n, image.width(), image.height());
                    let _ = std::fs::write(std::path::Path::new(&dossier).join(nom), octets);
                }
            }
        });
        if n >= 6 {
            QUITTER.store(true, SeqCst);
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }
}
