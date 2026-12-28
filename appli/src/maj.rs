//! Mise à jour de l'appli, depuis les versions publiées sur GitHub. Le programme de la carte est inclus dans l'appli.
use crate::http;
use sha2::{Digest, Sha256};

/// Où l'appli est publiée.
pub const DEPOT: &str = "adrien654/monitor-controller";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Programme de la carte livré avec cette appli, et sa version.
pub const CARTE: &[u8] = include_bytes!("../../carte/monitor-controller.bin");
const VERSION_H: &str = include_str!("../../carte/src/version.h");

#[derive(Clone, Default, PartialEq, Debug)]
pub enum Maj {
    #[default]
    Rien,
    Recherche,
    AJour,
    Disponible(Nouvelle),
    Telechargement(u8),
    Erreur(String),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Nouvelle {
    pub version: String,
    chemin: String,
    empreinte: String,
}

pub fn version_carte() -> &'static str {
    VERSION_H.split('"').nth(1).unwrap_or("0")
}

/// « 1.10.2 » vient après « 1.9.0 ».
fn nombres(v: &str) -> Option<[u32; 3]> {
    let mut n = v.trim_start_matches('v').split('.').map(|x| x.parse().ok());
    let r = [n.next()??, n.next()??, n.next()??];
    n.next().is_none().then_some(r)
}

pub fn plus_recente(a: &str, b: &str) -> bool {
    matches!((nombres(a), nombres(b)), (Some(a), Some(b)) if a > b)
}

pub fn empreinte(o: &[u8]) -> String {
    Sha256::digest(o).iter().map(|x| format!("{x:02x}")).collect()
}

fn lire_version(json: &[u8]) -> Result<Option<Nouvelle>, String> {
    let v: serde_json::Value = serde_json::from_slice(json).map_err(|_| t!("réponse illisible de GitHub", "unreadable answer from GitHub"))?;
    let version = v["tag_name"].as_str().unwrap_or("").trim_start_matches('v').to_owned();
    if !plus_recente(&version, VERSION) {
        return Ok(None);
    }
    let f = v["assets"].as_array().into_iter().flatten().find(|f| f["name"] == "Monitor-Controller.exe").ok_or(t!("cette version ne contient pas Monitor-Controller.exe", "this release does not contain Monitor-Controller.exe"))?;
    // GitHub calcule cette empreinte lui-même quand le fichier est déposé.
    let empreinte = f["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).filter(|e| e.len() == 64).ok_or(t!("empreinte absente", "missing checksum"))?;
    let debut = format!("/{DEPOT}/releases/download/");
    let chemin = f["browser_download_url"].as_str().and_then(|u| u.strip_prefix("https://github.com")).filter(|c| c.starts_with(&debut)).ok_or(t!("adresse inattendue", "unexpected address"))?;
    Ok(Some(Nouvelle { version, chemin: chemin.into(), empreinte: empreinte.to_lowercase() }))
}

pub fn chercher() -> Maj {
    let d = http::Demande { hote: "api.github.com", chemin: &format!("/repos/{DEPOT}/releases/latest"), cle: None, corps: None, redirections: true, max: 4 << 20 };
    let r = http::demander(&d, &mut |_, _| {}).and_then(|(statut, o)| match statut {
        200 => lire_version(&o),
        404 => Err(t!("aucune version publiée pour l'instant", "no release published yet").into()),
        403 | 429 => Err(t!("GitHub demande d'attendre un peu avant de réessayer", "GitHub asks to wait a little before trying again").into()),
        n => Err(tf!("GitHub répond par l'erreur {n}", "GitHub answers with error {n}")),
    });
    match r {
        Ok(Some(n)) => Maj::Disponible(n),
        Ok(None) => Maj::AJour,
        Err(e) => Maj::Erreur(e),
    }
}

/// Télécharge, vérifie, remplace l'appli puis lance la nouvelle. L'ancienne doit ensuite se fermer.
pub fn installer(n: &Nouvelle, avance: &mut dyn FnMut(u8)) -> Result<(), String> {
    let d = http::Demande { hote: "github.com", chemin: &n.chemin, cle: None, corps: None, redirections: true, max: 80 << 20 };
    let (statut, o) = http::demander(&d, &mut |lu, total| avance((lu * 100 / total.max(lu).max(1)) as u8))?;
    if statut != 200 {
        return Err(tf!("téléchargement refusé ({statut})", "download refused ({statut})"));
    }
    if empreinte(&o) != n.empreinte {
        return Err(t!("le fichier reçu ne correspond pas à son empreinte", "the downloaded file does not match its checksum").into());
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let (neuf, vieux) = (exe.with_extension("nouveau"), ancienne(&exe));
    let dire = |e: std::io::Error| tf!("écriture impossible dans le dossier de l'appli : {e}", "cannot write to the app's folder: {e}");
    std::fs::write(&neuf, o).map_err(dire)?;
    let _ = std::fs::remove_file(&vieux);
    // Windows accepte de renommer un programme qui tourne, mais pas de l'écraser.
    std::fs::rename(&exe, &vieux).map_err(dire)?;
    if let Err(e) = std::fs::rename(&neuf, &exe) {
        let _ = std::fs::rename(&vieux, &exe);
        return Err(dire(e));
    }
    std::process::Command::new(&exe).args(["--remplace", &std::process::id().to_string()]).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

pub fn ancienne(exe: &std::path::Path) -> std::path::PathBuf {
    exe.with_file_name("Monitor-Controller-ancienne.exe")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert!(plus_recente("v1.10.0", "1.9.9") && plus_recente("2.0.0", "1.99.99"));
        assert!(!plus_recente("1.0.0", "1.0.0") && !plus_recente("1.0.0-rc1", "0.9.0") && !plus_recente("", "1.0.0"));
        assert!(nombres(version_carte()).is_some());
        assert_eq!(empreinte(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn publication() {
        let j = |version: &str, url: &str, digest: &str| serde_json::json!({"tag_name": version, "assets": [{"name": "Monitor-Controller.exe", "browser_download_url": url, "digest": digest}]}).to_string();
        let bon = format!("https://github.com/{DEPOT}/releases/download/v99.0.0/Monitor-Controller.exe");
        let e = format!("sha256:{}", "ab".repeat(32));
        assert_eq!(lire_version(j("v99.0.0", &bon, &e).as_bytes()).unwrap().unwrap().version, "99.0.0");
        assert_eq!(lire_version(j("v0.0.1", &bon, &e).as_bytes()), Ok(None));
        for (u, d) in [("https://exemple.com/Monitor-Controller.exe", e.as_str()), ("https://github.com/autre/depot/releases/download/v99.0.0/Monitor-Controller.exe", &e), (&bon, ""), (&bon, "sha256:00")] {
            assert!(lire_version(j("v99.0.0", u, d).as_bytes()).is_err());
        }
    }
}
