//! Lien avec les assistants de programmation. Claude Code et Codex lancent « Monitor-Controller.exe --ia claude fini »
//! (ou codex ; travaille, attend, arret) à chaque étape, par leurs « hooks ».
//!
//! Une session qui travaille laisse un petit fichier à son nom dans sessions-en-cours, retiré quand elle s'arrête :
//! plusieurs sessions peuvent donc travailler en même temps, et l'appli peut démarrer après elles.
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, SystemTime};
use windows::core::HSTRING;
use windows::Win32::System::SystemInformation::{GetLocalTime, GetTickCount64};
use windows::Win32::System::Threading::{OpenEventW, SetEvent, EVENT_MODIFY_STATE};

/// Au-delà, la session a sûrement été coupée sans prévenir.
const OUBLI: Duration = Duration::from_secs(90 * 60);

pub const NOMS: [&str; 2] = ["Claude", "Codex"];
/// Nom dans le menu Démarrer, et début de l'identifiant du programme.
pub const PROGRAMMES: [(&str, &str); 2] = [("Claude", "Claude_"), ("Codex", "OpenAI.Codex_")];

/// Signaux à l'appli en service : Claude a fini, Claude attend, Codex a fini, Codex attend, l'activité a changé.
pub fn signaux(essai: bool) -> [HSTRING; 5] {
    ["ClaudeFini", "ClaudeAttend", "CodexFini", "CodexAttend", "Travail"].map(|n| HSTRING::from(format!("Fanal{}.{n}", if essai { ".Essai" } else { "" })))
}

// À côté de l'appli, et non dans AppData : les applis du Store y ont leur propre copie, invisible pour nous.
fn a_cote(nom: &str) -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.with_file_name(nom))
}

/// Ce que l'assistant envoie sur l'entrée du programme. Rien au bout d'une seconde : lancé à la main.
fn session() -> Option<String> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut s = String::new();
        let _ = std::io::stdin().take(1 << 20).read_to_string(&mut s);
        let _ = tx.send(s);
    });
    nom_de_session(&rx.recv_timeout(Duration::from_secs(1)).ok()?)
}

fn nom_de_session(json: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let s = v["session_id"].as_str()?;
    // Ce nom devient un nom de fichier : lettres, chiffres et tirets seulement.
    ((1..=64).contains(&s.len()) && s.bytes().all(|o| o.is_ascii_alphanumeric() || o == b'-')).then(|| s.to_owned())
}

/// Traite « --ia claude|codex fini|attend|travaille|arret », puis rend la main aussitôt.
pub fn recevoir(qui: &str, quoi: &str, essai: bool) {
    let q = usize::from(qui.eq_ignore_ascii_case("codex"));
    let (n, texte) = match quoi {
        "attend" => (q * 2 + 1, t!("attend", "is waiting")),
        "travaille" => (4, t!("travaille", "is working")),
        "arret" => (4, t!("s'arrête", "stops")),
        _ => (q * 2, t!("a fini", "is done")),
    };
    if let (Some(d), Some(s)) = (a_cote("sessions-en-cours"), if quoi == "attend" { None } else { session() }) {
        let f = d.join(format!("{q}-{s}"));
        if quoi == "travaille" {
            let _ = std::fs::create_dir_all(&d);
            let _ = std::fs::write(f, "");
        } else {
            let _ = std::fs::remove_file(f);
        }
    }
    let recu = unsafe { OpenEventW(EVENT_MODIFY_STATE, false, &signaux(essai)[n]).and_then(|s| SetEvent(s)) }.is_ok();
    noter(&format!("{} {texte}", NOMS[q]), recu);
}

/// Réglage à ajouter à l'assistant, prêt à coller dans son fichier.
pub fn reglage(q: usize) -> String {
    let exe = std::env::current_exe().map(|e| e.display().to_string()).unwrap_or_default();
    let qui = ["claude", "codex"][q];
    let etapes: &[(&str, &str)] = &[
        ("UserPromptSubmit", "travaille"),
        ("Stop", "fini"),
        (["Notification", "PermissionRequest"][q], "attend"),
        ("Interrupt", "arret"),
        ("SessionEnd", "arret"),
    ];
    let mut h = serde_json::Map::new();
    for (etape, quoi) in etapes {
        let mut groupe = serde_json::Map::new();
        if *etape == "Notification" {
            groupe.insert("matcher".into(), "permission_prompt|elicitation_dialog".into());
        }
        let hook = if q == 0 {
            serde_json::json!({"type": "command", "command": exe.replace('\\', "/"), "args": ["--ia", qui, quoi], "timeout": 5, "async": true})
        } else {
            let c = format!("& '{}' --ia {qui} {quoi}", exe.replace('\'', "''"));   // entre apostrophes, PowerShell n'interprète rien
            serde_json::json!({"type": "command", "command": c, "commandWindows": c, "timeout": 5})
        };
        groupe.insert("hooks".into(), serde_json::json!([hook]));
        h.insert((*etape).into(), serde_json::json!([groupe]));
    }
    serde_json::to_string_pretty(&serde_json::json!({"hooks": h})).unwrap_or_default()
}

/// Sessions au travail en ce moment, pour chaque assistant.
pub fn au_travail() -> [u8; 2] {
    let allumage = SystemTime::now() - Duration::from_millis(unsafe { GetTickCount64() });
    a_cote("sessions-en-cours").map_or([0; 2], |d| compter(&d, allumage))
}

fn compter(d: &Path, allumage: SystemTime) -> [u8; 2] {
    let mut n = [0u8; 2];
    let Ok(l) = std::fs::read_dir(d) else { return n };
    for f in l.flatten() {
        match f.metadata().and_then(|m| m.modified()) {
            Ok(t) if t >= allumage && t.elapsed().unwrap_or_default() < OUBLI => {
                let q = usize::from(f.file_name().to_string_lossy().starts_with("1-"));
                n[q] = n[q].saturating_add(1);
            }
            Ok(_) => {
                let _ = std::fs::remove_file(f.path());
            }
            Err(_) => {}
        }
    }
    n
}

/// Les derniers signaux, pour comprendre si l'un d'eux n'arrive pas.
fn noter(quoi: &str, recu: bool) {
    let Some(f) = a_cote("signaux.txt") else { return };
    let h = unsafe { GetLocalTime() };
    let suite = if recu { t!("transmis à l'écran", "sent to the screen") } else { t!("appli fermée, rien d'affiché", "app closed, nothing shown") };
    let avant = std::fs::read_to_string(&f).unwrap_or_default();
    let ligne = format!("{:02}/{:02}, {:02}:{:02}:{:02} : {quoi}, {suite}", h.wDay, h.wMonth, h.wHour, h.wMinute, h.wSecond);
    let mut lignes: Vec<&str> = avant.lines().collect();
    lignes.push(&ligne);
    let _ = std::fs::write(f, lignes[lignes.len().saturating_sub(20)..].join("\n") + "\n");
}

pub fn dernier_signal() -> Option<String> {
    std::fs::read_to_string(a_cote("signaux.txt")?).ok()?.lines().last().map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noms() {
        assert_eq!(nom_de_session(r#"{"session_id":"ab-12","prompt":"x"}"#).as_deref(), Some("ab-12"));
        for mauvais in [r#"{"session_id":"..\\x"}"#, r#"{"session_id":""}"#, "{}", "", r#"{"session_id":"a/b"}"#] {
            assert_eq!(nom_de_session(mauvais), None);
        }
    }

    #[test]
    fn reglages() {
        for q in 0..2 {
            let v: serde_json::Value = serde_json::from_str(&reglage(q)).unwrap();
            assert!(v["hooks"]["Stop"][0]["hooks"][0].to_string().contains("fini"));
        }
    }

    #[test]
    fn sessions() {
        let d = std::env::temp_dir().join(format!("fanal-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let hier = SystemTime::now() - Duration::from_secs(86400);
        assert_eq!(compter(&d, hier), [0, 0]);
        for s in ["0-a", "1-b"] {
            std::fs::write(d.join(s), "").unwrap();
        }
        assert_eq!(compter(&d, hier), [1, 1]);
        // Trop vieux, ou d'avant l'allumage du PC : oublié.
        let vieux = std::fs::File::options().write(true).open(d.join("0-a")).unwrap();
        vieux.set_modified(SystemTime::now() - Duration::from_secs(3 * 3600)).unwrap();
        drop(vieux);
        assert_eq!(compter(&d, hier), [0, 1]);
        assert_eq!(compter(&d, SystemTime::now() + Duration::from_secs(5)), [0, 0]);
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 0);
        let _ = std::fs::remove_dir(&d);
    }
}
