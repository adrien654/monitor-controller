//! Visites d'un site hébergé derrière Cloudflare, lues dans les statistiques de Cloudflare avec une clé en lecture seule.
//!
//! La clé est chiffrée par Windows pour ce compte (DPAPI) et n'est envoyée qu'à api.cloudflare.com, en HTTPS.
//! Cloudflare oublie les jours trop anciens : l'appli garde les siens, pour que le total ne baisse jamais.
use crate::http;
use crate::liaison::Vue;
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use windows::core::w;
use windows::Win32::Foundation::{LocalFree, HLOCAL};
use windows::Win32::Security::Cryptography::{CryptProtectData, CryptUnprotectData, CRYPT_INTEGER_BLOB};

pub const JOURS: usize = 30;
/// Page de création de la clé, déjà remplie : statistiques et liste des sites, en lecture.
pub const CREER_CLE: &str = "https://dash.cloudflare.com/profile/api-tokens?permissionGroupKeys=%5B%7B%22key%22%3A%22analytics%22%2C%22type%22%3A%22read%22%7D%2C%7B%22key%22%3A%22zone%22%2C%22type%22%3A%22read%22%7D%5D&accountId=%2A&zoneId=all&name=Monitor%20Controller";

type Historique = BTreeMap<String, u32>;

#[derive(Clone, PartialEq, Debug)]
pub struct Visites {
    pub total: u32,
    /// Du plus ancien à aujourd'hui.
    pub jours: [u32; JOURS],
    pub depuis: String,
}

#[derive(Clone, Default)]
pub struct Suivi {
    pub cle: bool,
    pub site: String,
    pub visites: Option<Visites>,
    pub erreur: Option<String>,
    pub en_cours: bool,
}

pub enum Ordre {
    /// Clé, puis nom du site.
    Cle(String, String),
    Oublier,
    Lire,
}

impl Visites {
    pub fn commande(v: Option<&Self>) -> String {
        match v {
            None => "VISITES -1".into(),
            Some(v) => format!("VISITES {} {}", v.total, v.jours.map(|n| n.min(65535).to_string()).join(" ")),
        }
    }

    fn depuis_historique(h: &Historique, aujourdhui: i64) -> Option<Self> {
        let depuis = h.iter().find(|j| *j.1 > 0)?.0.clone();
        let jours = std::array::from_fn(|i| h.get(&date(aujourdhui - (JOURS - 1 - i) as i64)).copied().unwrap_or(0));
        Some(Self { total: h.values().fold(0, |a, b| a.saturating_add(*b)), jours, depuis })
    }
}

// ---------- Dates (jours depuis 1970, en temps universel comme Cloudflare) ----------

fn aujourdhui() -> i64 {
    (SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() / 86400) as i64
}

fn date(jour: i64) -> String {
    let z = jour + 719_468;
    let ere = z.div_euclid(146_097);
    let je = z.rem_euclid(146_097);
    let ae = (je - je / 1460 + je / 36_524 - je / 146_096) / 365;
    let ja = je - (365 * ae + ae / 4 - ae / 100);
    let m = (5 * ja + 2) / 153;
    let (j, mois) = (ja - (153 * m + 2) / 5 + 1, if m < 10 { m + 3 } else { m - 9 });
    format!("{:04}-{mois:02}-{j:02}", ae + ere * 400 + (mois <= 2) as i64)
}

// ---------- Fichiers ----------

pub fn dossier() -> Option<PathBuf> {
    let d = PathBuf::from(std::env::var_os("APPDATA")?).join("Fanal");
    std::fs::create_dir_all(&d).ok()?;
    Some(d)
}

fn dpapi(o: &[u8], chiffrer: bool) -> Option<Vec<u8>> {
    let entree = CRYPT_INTEGER_BLOB { cbData: o.len() as u32, pbData: o.as_ptr() as *mut u8 };
    let mut sortie = CRYPT_INTEGER_BLOB::default();
    unsafe {
        if chiffrer {
            CryptProtectData(&entree, w!("Fanal"), None, None, None, 1, &mut sortie).ok()?;
        } else {
            CryptUnprotectData(&entree, None, None, None, None, 1, &mut sortie).ok()?;
        }
        let v = std::slice::from_raw_parts(sortie.pbData, sortie.cbData as usize).to_vec();
        LocalFree(Some(HLOCAL(sortie.pbData as *mut c_void)));
        Some(v)
    }
}

fn cle_valable(c: &str) -> bool {
    (20..=300).contains(&c.len()) && c.bytes().all(|o| o.is_ascii_alphanumeric() || b"-_.".contains(&o))
}

/// Nom de domaine seul, à partir de ce que l'utilisateur a tapé.
pub fn site_valable(s: &str) -> Option<String> {
    let s = s.trim().to_lowercase();
    let s = s.strip_prefix("https://").or_else(|| s.strip_prefix("http://")).unwrap_or(&s);
    let s = s.split('/').next()?.trim_start_matches("www.");
    (s.len() < 100 && s.contains('.') && !s.starts_with('.') && !s.ends_with('.') && s.bytes().all(|o| o.is_ascii_alphanumeric() || b"-.".contains(&o))).then(|| s.to_owned())
}

fn lire_site() -> String {
    dossier().and_then(|d| std::fs::read_to_string(d.join("site.txt")).ok()).and_then(|s| site_valable(&s)).unwrap_or_default()
}

fn lire_cle() -> Option<String> {
    let c = String::from_utf8(dpapi(&std::fs::read(dossier()?.join("cloudflare.cle")).ok()?, false)?).ok()?;
    cle_valable(&c).then_some(c)
}

fn lire_historique() -> Historique {
    dossier().and_then(|d| std::fs::read(d.join("visites.json")).ok()).and_then(|o| serde_json::from_slice(&o).ok()).unwrap_or_default()
}

fn ecrire_historique(h: &Historique) {
    // Écrit à côté puis renommé : une coupure de courant ne peut pas abîmer l'historique.
    if let (Some(d), Ok(o)) = (dossier(), serde_json::to_vec(h)) {
        let provisoire = d.join("visites.tmp");
        if std::fs::write(&provisoire, o).is_ok() {
            let _ = std::fs::rename(provisoire, d.join("visites.json"));
        }
    }
}

// ---------- Cloudflare ----------

fn demander(cle: &str, chemin: &str, corps: Option<&str>) -> Result<serde_json::Value, String> {
    let d = http::Demande { hote: "api.cloudflare.com", chemin, cle: Some(cle), corps, redirections: false, max: 4 << 20 };
    let (statut, o) = http::demander(&d, &mut |_, _| {})?;
    if [400, 401, 403].contains(&statut) {
        return Err(t!("Cloudflare refuse cette clé", "Cloudflare rejects this key").into());
    }
    let v: serde_json::Value = serde_json::from_slice(&o).map_err(|_| tf!("réponse illisible de Cloudflare ({statut})", "unreadable answer from Cloudflare ({statut})"))?;
    match v["errors"][0]["message"].as_str() {
        Some(m) => Err(tf!("Cloudflare répond : {}", "Cloudflare answers: {}", m.chars().take(160).collect::<String>())),
        None if statut != 200 => Err(tf!("Cloudflare répond par l'erreur {statut}", "Cloudflare answers with error {statut}")),
        None => Ok(v),
    }
}

fn lire_zone(v: &serde_json::Value) -> Option<String> {
    let z = v["result"][0]["id"].as_str()?;
    (z.len() == 32 && z.bytes().all(|o| o.is_ascii_hexdigit())).then(|| z.to_owned())
}

/// Jours qu'on peut remonter, et jours par demande.
fn lire_limites(v: &serde_json::Value) -> Option<(i64, i64)> {
    let l = &v["data"]["viewer"]["zones"][0]["settings"]["httpRequests1dGroups"];
    Some(((l["notOlderThan"].as_i64()? / 86400 - 1).clamp(1, 3650), (l["maxDuration"].as_i64()? / 86400).clamp(1, 100)))
}

fn lire_jours(v: &serde_json::Value, h: &mut Historique) -> bool {
    let Some(l) = v["data"]["viewer"]["zones"][0]["httpRequests1dGroups"].as_array() else { return false };
    for j in l {
        if let (Some(d), Some(n)) = (j["dimensions"]["date"].as_str(), j["uniq"]["uniques"].as_u64()) {
            if d.len() == 10 {
                h.insert(d.to_owned(), n.min(u32::MAX as u64) as u32);
            }
        }
    }
    true
}

fn relever(cle: &str, site: &str, zone: &mut Option<String>, h: &mut Historique) -> Result<(), String> {
    let graphql = |q: String| demander(cle, "/client/v4/graphql", Some(&serde_json::json!({ "query": q }).to_string()));
    if zone.is_none() {
        *zone = lire_zone(&demander(cle, &format!("/client/v4/zones?name={site}"), None)?);
    }
    let Some(z) = zone.as_deref() else { return Err(tf!("cette clé ne donne pas accès à {site}", "this key gives no access to {site}")) };
    let jour = aujourdhui();
    // Les deux derniers jours connus sont relus : ils n'étaient peut-être pas terminés.
    let connus = h.keys().next_back().and_then(|d| (0..400).find(|n| date(jour - n) == *d));
    let (recul, plage) = match connus {
        Some(n) if n < 7 => (n + 2, 7),
        _ => graphql(format!("{{viewer{{zones(filter:{{zoneTag:\"{z}\"}}){{settings{{httpRequests1dGroups{{notOlderThan maxDuration}}}}}}}}}}"))
            .ok().as_ref().and_then(lire_limites).unwrap_or((30, 30)),
    };
    let mut debut = jour - recul + 1;
    while debut <= jour {
        let fin = (debut + plage - 1).min(jour);
        let v = graphql(format!(
            "{{viewer{{zones(filter:{{zoneTag:\"{z}\"}}){{httpRequests1dGroups(limit:100,orderBy:[date_ASC],filter:{{date_geq:\"{}\",date_leq:\"{}\"}}){{dimensions{{date}} uniq{{uniques}}}}}}}}}}",
            date(debut), date(fin)
        ))?;
        if !lire_jours(&v, h) {
            return Err(tf!("cette clé ne donne pas accès aux statistiques de {site}", "this key gives no access to the analytics of {site}"));
        }
        debut = fin + 1;
    }
    Ok(())
}

pub fn demarrer(vue: Arc<Mutex<Vue>>, dire: impl Fn() + Send + 'static) -> Sender<Ordre> {
    let (tx, rx) = mpsc::channel();
    // Lue tout de suite : sans clé connue, la carte recevrait l'ordre d'effacer ses visites.
    let mut cle = lire_cle();
    vue.lock().unwrap().suivi.cle = cle.is_some();
    std::thread::spawn(move || {
        let mut h = lire_historique();
        let mut zone = None;
        let mut site = lire_site();
        let publier = |cle: bool, site: &str, h: &Historique, erreur: Option<String>, en_cours: bool| {
            let visites = if cle { Visites::depuis_historique(h, aujourdhui()) } else { None };
            vue.lock().unwrap().suivi = Suivi { cle, site: site.to_owned(), visites, erreur, en_cours };
            dire();
        };
        loop {
            let mut attente = Duration::from_secs(15 * 60);
            if let Some(c) = &cle {
                publier(true, &site, &h, None, true);
                let r = relever(c, &site, &mut zone, &mut h);
                if r.is_ok() {
                    ecrire_historique(&h);
                } else {
                    attente = Duration::from_secs(5 * 60);
                }
                publier(true, &site, &h, r.err(), false);
            } else {
                publier(false, &site, &h, None, false);
            }
            match rx.recv_timeout(attente) {
                Ok(Ordre::Cle(c, s)) => {
                    let c = c.trim().to_owned();
                    if let (true, Some(s), Some(d), Some(o)) = (cle_valable(&c), site_valable(&s), dossier(), dpapi(c.as_bytes(), true)) {
                        if std::fs::write(d.join("cloudflare.cle"), o).is_ok() && std::fs::write(d.join("site.txt"), &s).is_ok() {
                            if s != site {
                                h.clear(); // les visites d'un autre site
                            }
                            (cle, zone, site) = (Some(c), None, s);
                        }
                    }
                }
                Ok(Ordre::Oublier) => {
                    if let Some(d) = dossier() {
                        let _ = std::fs::remove_file(d.join("cloudflare.cle"));
                    }
                    (cle, zone) = (None, None);
                }
                Ok(Ordre::Lire) | Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    });
    tx
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn sites() {
        assert_eq!(site_valable(" https://www.Exemple.com/page ").as_deref(), Some("exemple.com"));
        for s in ["", "exemple", "a b.com", "x&y.com", ".com"] {
            assert_eq!(site_valable(s), None);
        }
    }

    #[test]
    fn dates() {
        assert_eq!((date(0), date(59), date(11_016)), ("1970-01-01".into(), "1970-03-01".into(), "2000-02-29".into()));
        assert_eq!(date(20_814), "2026-12-27");
    }

    #[test]
    fn reponses() {
        let z = "0123456789abcdef0123456789abcdef";
        assert_eq!(lire_zone(&json!({"result":[{"id":z}]})).as_deref(), Some(z));
        assert_eq!(lire_zone(&json!({"result":[{"id":"\"}}){x"}]})), None);
        assert_eq!(lire_zone(&json!({"result":[]})), None);
        let l = json!({"data":{"viewer":{"zones":[{"settings":{"httpRequests1dGroups":{"notOlderThan":31622400,"maxDuration":31622400}}}]}}});
        assert_eq!(lire_limites(&l), Some((365, 100)));
        let mut h = Historique::new();
        let v = json!({"data":{"viewer":{"zones":[{"httpRequests1dGroups":[
            {"dimensions":{"date":"2026-12-26"},"uniq":{"uniques":40}},{"dimensions":{"date":"2026-12-27"},"uniq":{"uniques":12}}]}]}}});
        assert!(lire_jours(&v, &mut h) && lire_jours(&v, &mut h));
        assert!(!lire_jours(&json!({"data":{"viewer":{"zones":[]}}}), &mut h));
        let s = Visites::depuis_historique(&h, 20_814).unwrap();
        assert_eq!((s.total, s.jours[28], s.jours[29], s.depuis.as_str()), (52, 40, 12, "2026-12-26"));
        assert!(Visites::commande(Some(&s)).ends_with(" 0 40 12"));
        assert_eq!(Visites::commande(Some(&s)).split(' ').count(), 2 + JOURS);
    }

    #[test]
    fn cle() {
        let c = "abcDEF_123-456.7890xyz";
        let o = dpapi(c.as_bytes(), true).unwrap();
        assert!(!o.windows(6).any(|x| x == b"abcDEF"));
        assert_eq!(dpapi(&o, false).unwrap(), c.as_bytes());
        assert!(cle_valable(c) && !cle_valable("abc\r\nHost: x aaaaaaaaaaaaaaaa") && !cle_valable("court"));
    }

    /// Demande le réseau : une clé inventée doit être refusée clairement par le vrai service.
    #[test]
    fn cle_refusee() {
        let r = relever("cle_inventee_pour_essai_0000", "exemple.com", &mut None, &mut Historique::new());
        assert!(matches!(r.as_ref().map_err(String::as_str), Err("Cloudflare refuse cette clé" | "api.cloudflare.com est injoignable")), "{r:?}");
        println!("{r:?}");
    }
}
