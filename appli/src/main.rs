//! Monitor Controller : réglages de l'écran, par USB, et envoi des performances du PC.
//! Fenêtre fermée, l'appli reste près de l'horloge pour continuer à envoyer les mesures.
#![cfg_attr(not(any(test, debug_assertions)), windows_subsystem = "windows")]

#[macro_use]
mod langue;
mod http;
mod ia;
mod image;
mod liaison;
mod maj;
mod notif;
mod reglages;
mod temperatures;
mod ui;
mod visites;

use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use windows::core::w;
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HANDLE, LPARAM, WPARAM};
use windows::Win32::System::Threading::{
    CreateEventW, GetCurrentThreadId, OpenProcess, SetEvent, WaitForMultipleObjects, WaitForSingleObject, INFINITE, PROCESS_SYNCHRONIZE,
};
use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, PostThreadMessageW, MSG, WM_NULL};

static OUVRIR: AtomicBool = AtomicBool::new(false);
pub static QUITTER: AtomicBool = AtomicBool::new(false);
/// Fenêtre ouverte, pour la ramener devant, la redessiner ou la fermer.
pub static FENETRE: Mutex<Option<eframe::egui::Context>> = Mutex::new(None);

/// Réglage d'essai donné par une variable d'environnement. La version publiée n'en lit aucune : personne ne peut
/// s'en servir pour lui faire lancer un autre programme.
pub fn essai(nom: &str) -> Option<std::ffi::OsString> {
    if cfg!(any(test, debug_assertions)) { std::env::var_os(nom) } else { None }
}

fn redessiner() {
    if let Some(ctx) = &*FENETRE.lock().unwrap() {
        ctx.request_repaint();
    }
}

fn demander(drapeau: &AtomicBool) {
    drapeau.store(true, SeqCst);
    redessiner();
}

/// L'appli a été relancée ou l'icône cliquée alors que la fenêtre était déjà ouverte.
pub fn ramener() -> bool {
    OUVRIR.swap(false, SeqCst)
}

fn main() {
    // Un seul exemplaire : relancer l'appli ouvre la fenêtre de celui qui tourne. Les essais restent à part.
    let essai = essai("FANAL_SIMU").is_some();
    langue::charger();
    // Appelé par un assistant (Claude Code, Codex) : prévient l'appli si elle tourne, puis s'arrête.
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--ia") {
        let mot = |n: usize| args.get(i + n).map_or("", String::as_str);
        ia::recevoir(mot(1), mot(2), essai);
        return;
    }
    // Après une mise à jour : attend que l'ancienne appli soit partie, puis l'efface.
    if let Some(i) = args.iter().position(|a| a == "--remplace") {
        if let Some(Ok(p)) = args.get(i + 1).and_then(|n| n.parse().ok()).map(|n| unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, n) }) {
            unsafe { WaitForSingleObject(p, 15_000) };
        }
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::fs::remove_file(maj::ancienne(&exe));
        }
    }
    let nom = if essai { w!("Fanal.Essai") } else { w!("Fanal.Ouvrir") };
    let signal = unsafe { CreateEventW(None, false, false, nom) };
    let deja = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    if let Ok(signal) = signal {
        if deja {
            let _ = unsafe { SetEvent(signal) };
            return;
        }
        let adresse = signal.0 as usize;
        let fil = unsafe { GetCurrentThreadId() };
        std::thread::spawn(move || loop {
            unsafe { WaitForSingleObject(HANDLE(adresse as *mut _), INFINITE) };
            demander(&OUVRIR);
            let _ = unsafe { PostThreadMessageW(fil, WM_NULL, WPARAM(0), LPARAM(0)) };
        });
    }

    let vue = Arc::new(Mutex::new(liaison::Vue::default()));
    // Icônes de Claude et de Codex, si ces programmes sont installés sur ce PC. Aucune n'est livrée avec l'appli.
    vue.lock().unwrap().logos = ia::PROGRAMMES.map(|(n, id)| image::programme_installe(n, id).and_then(|i| image::icone(&i)));
    // Vos propres personnages, dans le dossier « personnages » à côté de l'appli.
    let dossier = crate::essai("FANAL_PERSONNAGES").map(Into::into).or_else(|| Some(std::env::current_exe().ok()?.with_file_name("personnages"))).unwrap_or_default();
    vue.lock().unwrap().persos = ["claude.png", "codex.png"].map(|n| image::personnage(&dossier.join(n)));
    let v = vue.clone();
    std::thread::spawn(move || {
        let mut capteurs = temperatures::Capteurs::new();
        std::thread::sleep(std::time::Duration::from_millis(400));
        loop {
            let m = capteurs.lire();
            let n = ia::au_travail();
            {
                let mut v = v.lock().unwrap();
                (v.mesures, v.travail) = (m, n);
            }
            redessiner();
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    });
    // Lancé avant la liaison : l'état de la clé doit être connu avant de parler à la carte.
    let tx_visites = visites::demarrer(vue.clone(), redessiner);
    let tx = liaison::demarrer(vue.clone(), redessiner);
    let signaux: Vec<usize> =
        ia::signaux(essai).iter().filter_map(|n| unsafe { CreateEventW(None, false, false, n) }.ok()).map(|h| h.0 as usize).collect();
    let (tx_ia, vue_ia) = (tx.clone(), vue.clone());
    std::thread::spawn(move || {
        let signaux: Vec<HANDLE> = signaux.into_iter().map(|h| HANDLE(h as *mut _)).collect();
        loop {
            let n = unsafe { WaitForMultipleObjects(&signaux, false, INFINITE) }.0;
            if n as usize >= signaux.len() {
                return;
            }
            vue_ia.lock().unwrap().travail = ia::au_travail();
            if n < 4 && tx_ia.send(liaison::Demande::Ia(n as u8 / 2, n as u8 % 2 + 1)).is_err() {
                return;
            }
        }
    });

    let menu = Menu::new();
    let (ouvrir, quitter) = (MenuItem::new(t!("Ouvrir", "Open"), true, None), MenuItem::new(t!("Quitter", "Quit"), true, None));
    let _ = menu.append_items(&[&ouvrir, &quitter]);
    let (id_ouvrir, id_quitter) = (ouvrir.id().clone(), quitter.id().clone());
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
        if e.id == id_quitter {
            demander(&QUITTER);
        } else if e.id == id_ouvrir {
            demander(&OUVRIR);
        }
    }));
    TrayIconEvent::set_event_handler(Some(|e: TrayIconEvent| {
        if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
            demander(&OUVRIR);
        }
    }));
    let i = ui::icone();
    let mut icone = TrayIconBuilder::new().with_tooltip("Monitor Controller").with_menu(Box::new(menu)).with_menu_on_left_click(false);
    if let Ok(i) = Icon::from_rgba(i.rgba, i.width, i.height) {
        icone = icone.with_icon(i);
    }
    let _icone = icone.build();

    // « --discret » : démarrage avec Windows, sans ouvrir la fenêtre.
    OUVRIR.store(!std::env::args().any(|a| a == "--discret"), SeqCst);
    let mut msg = MSG::default();
    while !QUITTER.load(SeqCst) {
        if OUVRIR.swap(false, SeqCst) {
            // La fenêtre n'existe que lorsqu'elle est ouverte : fermée, plus rien n'est dessiné.
            let _ = ui::ouvrir(vue.clone(), tx.clone(), tx_visites.clone());
            *FENETRE.lock().unwrap() = None;
            vue.lock().unwrap().fenetre = false;
            ouvrir.set_text(t!("Ouvrir", "Open"));      // la langue a pu changer
            quitter.set_text(t!("Quitter", "Quit"));
            continue;
        }
        if unsafe { GetMessageW(&mut msg, None, 0, 0) }.0 <= 0 {
            break;
        }
        unsafe { DispatchMessageW(&msg) };
    }
}
