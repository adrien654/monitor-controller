//! Langue de l'appli et de l'écran : français ou anglais. Au premier lancement, celle de Windows.
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static ANGLAIS: AtomicBool = AtomicBool::new(false);

pub fn en() -> bool {
    ANGLAIS.load(Relaxed)
}

/// Texte dans la langue choisie : t!("français", "anglais").
macro_rules! t {
    ($fr:expr, $en:expr) => {
        if crate::langue::en() { $en } else { $fr }
    };
}

/// Pareil, avec des valeurs à insérer comme dans format!.
macro_rules! tf {
    ($fr:literal, $en:literal $(, $a:expr)* $(,)?) => {
        if crate::langue::en() { format!($en $(, $a)*) } else { format!($fr $(, $a)*) }
    };
}

pub fn choisi((fr, en): (&'static str, &'static str)) -> &'static str {
    t!(fr, en)
}

fn fichier() -> Option<std::path::PathBuf> {
    Some(crate::visites::dossier()?.join("langue.txt"))
}

pub fn charger() {
    let anglais = match fichier().and_then(|f| std::fs::read_to_string(f).ok()).as_deref().map(str::trim) {
        Some("fr") => false,
        Some("en") => true,
        _ => (unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() } & 0x3FF) != 0x0C,
    };
    ANGLAIS.store(anglais, Relaxed);
}

pub fn choisir(anglais: bool) {
    ANGLAIS.store(anglais, Relaxed);
    if let Some(f) = fichier() {
        let _ = std::fs::write(f, if anglais { "en" } else { "fr" });
    }
}

/// Refus de la carte : elle les envoie sans accents, et toujours en français.
pub fn de_la_carte(e: &str) -> String {
    const REFUS: [(&str, &str, &str); 10] = [
        ("nom ou mot de passe incorrect", "nom ou mot de passe incorrect", "wrong name or password"),
        ("enregistrement impossible", "enregistrement impossible", "it could not be saved"),
        ("demande incorrecte", "demande incorrecte", "invalid request"),
        ("pas assez de place", "pas assez de place", "not enough space"),
        ("aucune mise a jour en cours", "aucune mise à jour en cours", "no update in progress"),
        ("morceau inattendu", "morceau inattendu", "unexpected chunk"),
        ("ecriture impossible", "écriture impossible", "write failed"),
        ("mise a jour incomplete", "mise à jour incomplète", "incomplete update"),
        ("empreinte differente", "empreinte différente", "checksum mismatch"),
        ("programme refuse", "programme refusé", "firmware rejected"),
    ];
    REFUS.iter().find(|r| r.0 == e).map_or(e.to_owned(), |r| t!(r.1, r.2).to_owned())
}
