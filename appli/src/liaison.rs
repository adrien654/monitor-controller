//! Dialogue avec la carte (voir ../../carte/src/protocole.h), dans un fil à part pour ne jamais bloquer la fenêtre.
use crate::reglages::{depuis_hexa, hexa, Reglages};
use crate::maj::{self, Maj};
use crate::temperatures::Mesures;
use crate::visites::{Suivi, Visites};
use std::collections::HashMap;
use std::io::{ErrorKind, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Version du dialogue comprise par cette appli (NUMERO dans protocole.h).
const PROTOCOLE: u32 = 10;
const VITESSE: u32 = 460_800;
/// Puces USB des cartes ESP32 : CP210x, CH340, FTDI, Espressif.
const PUCES: [u16; 4] = [0x10C4, 0x1A86, 0x0403, 0x303A];

pub enum Demande {
    Regler(Reglages),
    Defaut,
    Montrer(usize),
    Fete,
    Etoile,
    /// Assistant (0 Claude, 1 Codex), puis 1 : il a fini, 2 : il attend une réponse, 3 : essai du travail.
    Ia(u8, u8),
    /// Image de 2048 octets ; rien pour l'oublier.
    Image(Option<Vec<u8>>),
    MajCarte,
    Actualiser,
    Wifi(String, String),
}

#[derive(Clone, PartialEq, Debug, Default)]
pub enum Connexion {
    #[default]
    Recherche,
    /// Un port existe mais une autre appli l'utilise.
    Occupe(String),
    /// Le port s'ouvre mais la carte ne répond pas à l'appli.
    Muette(String),
    /// C'est bien l'écran, mais avec un programme trop ancien.
    Ancienne(String),
    Reliee(String),
}

/// Ce que la carte sait d'un projet GitHub.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Projet {
    pub depot: String,
    /// Dernière réponse de GitHub : 200 tout va bien, 404 projet introuvable, 0 pas encore lu.
    pub code: i32,
    pub total: u32,
    pub etoiles: u32,
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Etat {
    pub ecran: bool,
    pub wifi: Option<(String, i32)>,
    pub enregistre: bool,
    /// Version du programme de la carte.
    pub version: String,
    pub projets: Vec<Projet>,
}

#[derive(Default)]
pub struct Vue {
    pub connexion: Connexion,
    pub etat: Etat,
    pub image: Option<Vec<u8>>,
    /// Réglages lus dans la carte ; le numéro change quand la fenêtre doit les reprendre.
    pub reglages: Option<(u32, Reglages)>,
    pub wifi: Option<Result<(), String>>,
    pub mesures: Mesures,
    pub suivi: Suivi,
    /// Sessions au travail de chaque assistant.
    pub travail: [u8; 2],
    /// Icônes des assistants installés, pour la carte.
    pub logos: [Option<Vec<u8>>; 2],
    /// Personnages choisis à la place de Bip, dix poses chacun.
    pub persos: [Option<Vec<u8>>; 2],
    pub maj: Maj,
    /// Mise à jour de la carte : avancement en %, ou ce qui a coincé.
    pub maj_carte: Option<Result<u8, String>>,
    /// Fenêtre ouverte : sans elle, inutile de demander l'image.
    pub fenetre: bool,
}

pub fn somme(o: &[u8]) -> u16 {
    o.iter().fold(0u16, |v, x| v.wrapping_mul(31).wrapping_add(*x as u16))
}

pub fn ligne(commande: &str) -> Vec<u8> {
    let s = format!("@LC {commande}");
    format!("{s} *{:04x}\n", somme(s.as_bytes())).into_bytes()
}

/// Contenu d'une réponse, si elle est arrivée intacte.
fn ouvrir_ligne(o: &[u8]) -> Option<(String, String)> {
    let s = std::str::from_utf8(o).ok()?.trim_end();
    let debut = s.find("#LC ")?;
    let (corps, fin) = s[debut..].rsplit_once(" *")?;
    if u16::from_str_radix(fin, 16).ok()? != somme(corps.as_bytes()) {
        return None;
    }
    let (nom, reste) = corps[4..].split_once(' ').unwrap_or((&corps[4..], ""));
    Some((nom.into(), reste.into()))
}

fn base64(s: &str) -> Option<Vec<u8>> {
    let mut v = Vec::with_capacity(s.len() / 4 * 3);
    for bloc in s.as_bytes().chunks_exact(4) {
        let mut n = 0u32;
        for c in bloc {
            let x = match c {
                b'A'..=b'Z' => c - b'A',
                b'a'..=b'z' => c - b'a' + 26,
                b'0'..=b'9' => c - b'0' + 52,
                b'+' => 62,
                b'/' => 63,
                _ => return None,
            };
            n = n << 6 | x as u32;
        }
        v.extend(&n.to_be_bytes()[1..]);
    }
    v.truncate(1024);
    (v.len() == 1024).then_some(v)
}

fn en_base64(o: &[u8]) -> String {
    const B: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(o.len().div_ceil(3) * 4);
    for c in o.chunks(3) {
        let n = u32::from_be_bytes([0, c[0], *c.get(1).unwrap_or(&0), *c.get(2).unwrap_or(&0)]);
        for i in 0..4 {
            s.push(if i <= c.len() { B[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    s
}

fn lire_etat(s: &str) -> Option<Etat> {
    let v = |nom: &str| s.split(' ').find_map(|m| m.strip_prefix(nom)?.strip_prefix('='));
    let nom = String::from_utf8_lossy(&depuis_hexa(v("nom")?)?).into_owned();
    Some(Etat {
        ecran: v("ecran")? == "1",
        wifi: (v("wifi")? == "1").then_some((nom, v("force")?.parse().ok()?)),
        enregistre: v("enregistre")? == "1",
        version: v("version")?.to_owned(),
        projets: v("projets").unwrap_or("").split(',').filter_map(lire_projet).collect(),
    })
}

fn lire_projet(s: &str) -> Option<Projet> {
    let mut m = s.split(':');
    Some(Projet { depot: m.next().filter(|d| !d.is_empty())?.to_owned(), code: m.next()?.parse().ok()?, total: m.next()?.parse().ok()?, etoiles: m.next()?.parse().ok()? })
}

/// Prévient quand un projet suivi gagne des étoiles, même si c'est arrivé pendant que l'appli était fermée.
struct Etoiles(Vec<(String, u32)>);

impl Etoiles {
    fn fichier() -> Option<std::path::PathBuf> {
        Some(crate::visites::dossier()?.join("etoiles.txt"))
    }

    /// Une ligne par projet : son nom, puis ses étoiles.
    fn lire() -> Self {
        let t = Self::fichier().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
        Self(t.lines().filter_map(|l| l.trim().split_once(' ')).filter_map(|(d, n)| Some((d.to_owned(), n.parse().ok()?))).collect())
    }

    /// Projets qui ont gagné des étoiles depuis la dernière fois, et combien.
    fn gagnees(&mut self, projets: &[Projet]) -> Vec<(Projet, u32)> {
        let (mut gains, mut change) = (vec![], false);
        for p in projets.iter().filter(|p| p.code == 200) {
            match self.0.iter_mut().find(|e| e.0 == p.depot) {
                Some(e) if e.1 == p.etoiles => continue,
                Some(e) => {
                    if p.etoiles > e.1 {
                        gains.push((p.clone(), p.etoiles - e.1));
                    }
                    e.1 = p.etoiles;
                }
                None => self.0.push((p.depot.clone(), p.etoiles)),
            }
            change = true;
        }
        if let Some(f) = Self::fichier().filter(|_| change && !cfg!(test) && crate::essai("FANAL_SIMU").is_none()) {
            let _ = std::fs::write(f, self.0.iter().map(|(d, n)| format!("{d} {n}\n")).collect::<String>());
        }
        gains
    }

    fn verifier(&mut self, e: &Etat) {
        for (p, n) in self.gagnees(&e.projets) {
            if crate::essai("FANAL_SIMU").is_none() {
                let titre = if n > 1 { tf!("★ {n} nouvelles étoiles", "★ {n} new stars") } else { t!("★ Une nouvelle étoile", "★ A new star").into() };
                crate::notif::afficher(&titre, &tf!("{} en a maintenant {}.", "{} now has {}.", p.depot, p.etoiles));
            }
        }
    }
}

enum Flux {
    Serie(Box<dyn serialport::SerialPort>),
    /// Pour les essais : la carte simulée par outils/simulation.cpp.
    Simulation(Child, Receiver<Vec<u8>>),
}

impl Flux {
    fn ouvrir(port: &str) -> std::io::Result<Self> {
        if let Some(programme) = port.strip_prefix("simu:") {
            let mut p = Command::new(programme).arg("--serie").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
            let mut sortie = p.stdout.take().unwrap();
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let mut t = [0u8; 2048];
                while let Ok(n @ 1..) = sortie.read(&mut t) {
                    if tx.send(t[..n].to_vec()).is_err() {
                        break;
                    }
                }
            });
            return Ok(Self::Simulation(p, rx));
        }
        let mut s = serialport::new(port, VITESSE).timeout(Duration::from_millis(10)).dtr_on_open(false).open()?;
        // DTR et RTS au repos, sinon la carte reste en redémarrage.
        s.write_request_to_send(false)?;
        Ok(Self::Serie(s))
    }

    fn lire(&mut self) -> std::io::Result<Vec<u8>> {
        match self {
            Self::Serie(s) => {
                let mut t = [0u8; 2048];
                match s.read(&mut t) {
                    Ok(n) => Ok(t[..n].to_vec()),
                    Err(e) if passager(&e) => Ok(vec![]),
                    Err(e) => Err(e),
                }
            }
            Self::Simulation(_, rx) => match rx.recv_timeout(Duration::from_millis(10)) {
                Ok(v) => Ok(v),
                Err(mpsc::RecvTimeoutError::Timeout) => Ok(vec![]),
                Err(_) => Err(ErrorKind::UnexpectedEof.into()),
            },
        }
    }

    fn ecrire(&mut self, o: &[u8]) -> std::io::Result<()> {
        match self {
            Self::Serie(s) => {
                let (mut fait, debut) = (0, Instant::now());
                while fait < o.len() {
                    match s.write(&o[fait..]) {
                        Ok(n) => fait += n,
                        Err(e) if passager(&e) && debut.elapsed() < Duration::from_secs(1) => {}
                        Err(e) => return Err(e),
                    }
                }
                Ok(())
            }
            Self::Simulation(p, _) => {
                let e = p.stdin.as_mut().unwrap();
                e.write_all(o)?;
                e.flush()
            }
        }
    }
}

impl Drop for Flux {
    fn drop(&mut self) {
        if let Self::Simulation(p, _) = self {
            let _ = p.kill();
            let _ = p.wait();
        }
    }
}

fn passager(e: &std::io::Error) -> bool {
    matches!(e.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock | ErrorKind::Interrupted)
}

struct Liaison {
    flux: Flux,
    recu: Vec<u8>,
}

impl Liaison {
    fn envoyer(&mut self, commande: &str) -> std::io::Result<()> {
        self.flux.ecrire(&ligne(commande))
    }

    fn reponses(&mut self) -> std::io::Result<Vec<(String, String)>> {
        self.recu.extend(self.flux.lire()?);
        let mut v = vec![];
        while let Some(fin) = self.recu.iter().position(|o| *o == b'\n') {
            let l: Vec<u8> = self.recu.drain(..=fin).collect();
            v.extend(ouvrir_ligne(&l));
        }
        if self.recu.len() > 8192 {
            self.recu.clear();
        }
        Ok(v)
    }

    /// Attend que la carte se présente ; elle a pu redémarrer à l'ouverture du port.
    /// Renvoie la version de son programme.
    fn bonjour(&mut self) -> Option<u32> {
        let debut = Instant::now();
        let mut demande: Option<Instant> = None;
        while debut.elapsed() < Duration::from_secs(4) {
            if demande.is_none_or(|d| d.elapsed() > Duration::from_millis(300)) {
                demande = Some(Instant::now());
                // Le premier saut de ligne écarte ce qu'une autre appli aurait commencé à envoyer.
                if self.flux.ecrire(b"\n").and_then(|_| self.envoyer("ETAT")).is_err() {
                    return None;
                }
            }
            match self.reponses() {
                Ok(r) => {
                    if let Some(e) = r.iter().find(|x| x.0 == "ETAT") {
                        return Some(e.1.split(' ').find_map(|m| m.strip_prefix("proto=")?.parse().ok()).unwrap_or(0));
                    }
                }
                Err(_) => return None,
            }
        }
        None
    }

    /// Attend une réponse à un morceau. Rien si elle s'est perdue.
    fn accuse(&mut self, nom: &str, delai: Duration) -> std::io::Result<Option<Result<String, String>>> {
        let debut = Instant::now();
        while debut.elapsed() < delai {
            for (n, reste) in self.reponses()? {
                if n == nom {
                    return Ok(Some(Ok(reste)));
                } else if n == format!("REFUS{nom}") {
                    return Ok(Some(Err(crate::langue::de_la_carte(&reste))));
                }
            }
        }
        Ok(None)
    }

    /// Envoie à la carte son programme. Elle ne l'adopte qu'une fois l'empreinte vérifiée, puis redémarre.
    fn mettre_a_jour(&mut self, programme: &[u8], avance: &mut dyn FnMut(u8)) -> std::io::Result<Result<(), String>> {
        self.envoyer(&format!("MAJ {} {}", programme.len(), maj::empreinte(programme)))?;
        match self.accuse("MAJ", Duration::from_secs(5))? {
            Some(Ok(_)) => {}
            Some(Err(e)) => return Ok(Err(e)),
            None => return Ok(Err(t!("la carte ne répond pas", "the board does not answer").into())),
        }
        for (i, bloc) in programme.chunks(510).enumerate() {
            let commande = format!("MAJD {} {}", i * 510, en_base64(bloc));
            let attendu = (i * 510 + bloc.len()).to_string();
            let mut essais = 0;
            loop {
                self.envoyer(&commande)?;
                match self.accuse("MAJ", Duration::from_secs(2))? {
                    Some(Ok(p)) if p == attendu => break,
                    Some(Err(e)) => return Ok(Err(e)),
                    _ => {}
                }
                essais += 1;
                if essais == 5 {
                    return Ok(Err(t!("la liaison USB est trop mauvaise", "the USB link is too unreliable").into()));
                }
            }
            avance((attendu.parse::<usize>().unwrap() * 100 / programme.len()) as u8);
        }
        self.envoyer("MAJF")?;
        Ok(match self.accuse("MAJ", Duration::from_secs(8))? {
            Some(r) => r.map(|_| ()),
            None => Err(t!("la carte n'a pas confirmé la fin", "the board did not confirm the end").into()),
        })
    }

    fn maj_carte(&mut self, vue: &Mutex<Vue>, dire: &dyn Fn()) -> std::io::Result<()> {
        let noter = |r: Option<Result<u8, String>>| {
            vue.lock().unwrap().maj_carte = r;
            dire();
        };
        noter(Some(Ok(0)));
        let r = self.mettre_a_jour(maj::CARTE, &mut |n| noter(Some(Ok(n))));
        match &r {
            Ok(Ok(())) => noter(Some(Ok(100))),
            Ok(Err(e)) => noter(Some(Err(e.clone()))),
            Err(_) => noter(Some(Err(t!("la carte a été débranchée", "the board was unplugged").into()))),
        }
        r.map(|_| ())
    }

    fn envoyer_image(&mut self, i: Option<Vec<u8>>) -> std::io::Result<()> {
        let Some(i) = i else { return self.envoyer("PHOTO OUBLIER") };
        for (n, bloc) in i.chunks(128).enumerate() {
            self.envoyer(&format!("PHOTO {n} {}", en_base64(bloc)))?;
            std::thread::sleep(Duration::from_millis(15));
        }
        self.envoyer("PHOTO FIN")
    }

    /// Carte dont le programme parle une autre version du dialogue : on peut seulement la mettre à jour.
    fn suivre_ancienne(&mut self, vue: &Mutex<Vue>, demandes: &Receiver<Demande>, dire: &dyn Fn()) -> std::io::Result<()> {
        let (mut signe, mut etat) = (Instant::now(), Instant::now());
        loop {
            if !self.reponses()?.is_empty() {
                signe = Instant::now();
            }
            while let Ok(d) = demandes.try_recv() {
                if matches!(d, Demande::MajCarte) {
                    return self.maj_carte(vue, dire);
                }
            }
            if etat.elapsed() > Duration::from_secs(1) {
                etat = Instant::now();
                self.envoyer("ETAT")?;
            }
            if signe.elapsed() > Duration::from_secs(5) {
                return Ok(());
            }
        }
    }

    fn suivre(&mut self, vue: &Mutex<Vue>, demandes: &Receiver<Demande>, dire: &dyn Fn()) -> std::io::Result<()> {
        let ancien = Instant::now() - Duration::from_secs(5);
        let (mut signe, mut etat, mut image, mut mesures) = (Instant::now(), ancien, ancien, ancien);
        let mut image_attendue = false;
        let (mut visites, mut visites_dites) = (ancien, String::new());
        let (mut travail, mut travail_dit) = (ancien, [u8::MAX; 2]);
        // Réglages à envoyer, et dernier envoi resté sans réponse.
        let (mut voulu, mut envoye): (Option<Reglages>, Option<(Instant, Reglages)>) = (None, None);
        let mut dernier_envoi = ancien;
        let mut reprendre = true;
        let mut etoiles = Etoiles::lire();
        // Icônes des assistants : la carte les garde, elle n'écrit que si elles changent.
        let (logos, persos) = {
            let v = vue.lock().unwrap();
            (v.logos.clone(), v.persos.clone())
        };
        for (q, l) in logos.iter().enumerate() {
            self.envoyer(&l.as_ref().map_or(format!("LOGO {q} OUBLIER"), |l| format!("LOGO {q} {}", en_base64(l))))?;
        }
        for (q, p) in persos.iter().enumerate() {
            let Some(p) = p else { self.envoyer(&format!("PERSO {q} OUBLIER"))?; continue };
            for (i, pose) in p.chunks(crate::image::POSE).enumerate() {
                self.envoyer(&format!("PERSO {q} {i} {}", en_base64(pose)))?;
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        self.envoyer("LIRE")?;
        loop {
            for (nom, reste) in self.reponses()? {
                signe = Instant::now();
                let mut v = vue.lock().unwrap();
                match nom.as_str() {
                    "ETAT" => {
                        v.etat = lire_etat(&reste).unwrap_or_default();
                        etoiles.verifier(&v.etat);
                    }
                    "IMAGE" => {
                        image_attendue = false;
                        if let Some(i) = base64(&reste) {
                            v.image = Some(i);
                        }
                    }
                    "REGLAGES" => {
                        envoye = None;
                        if let (true, Some(mut r)) = (reprendre, Reglages::lire(&reste)) {
                            reprendre = false;
                            let langue = crate::langue::en() as u8;   // l'écran suit la langue de l'appli
                            if r.langue != langue {
                                r.langue = langue;
                                voulu = Some(r.clone());
                            }
                            let n = v.reglages.as_ref().map_or(0, |x| x.0) + 1;
                            v.reglages = Some((n, r));
                        }
                    }
                    "OK" if reste == "wifi" => v.wifi = Some(Ok(())),
                    "REFUS" => v.wifi = Some(Err(crate::langue::de_la_carte(&reste))),
                    _ => {}
                }
                drop(v);
                dire();
            }
            while let Ok(d) = demandes.try_recv() {
                match d {
                    Demande::Regler(r) => voulu = Some(r),
                    Demande::Defaut => {
                        (voulu, envoye, reprendre) = (None, None, true);
                        self.envoyer("DEFAUT")?;
                    }
                    Demande::Montrer(n) => self.envoyer(&format!("MONTRER {n}"))?,
                    Demande::Fete => self.envoyer("FETE")?,
                    Demande::Etoile => self.envoyer("ETOILE")?,
                    Demande::Ia(q, n) => self.envoyer(&format!("IA {q} {n}"))?,
                    Demande::Image(i) => self.envoyer_image(i)?,
                    Demande::MajCarte => return self.maj_carte(vue, dire),
                    Demande::Actualiser => self.envoyer("ACTUALISER")?,
                    Demande::Wifi(n, p) => self.envoyer(&format!("WIFI {} {}", hexa(n.as_bytes()), hexa(p.as_bytes())))?,
                }
            }
            // Un curseur qu'on tire produit beaucoup de valeurs : seule la dernière compte.
            if voulu.is_none() && envoye.as_ref().is_some_and(|e| e.0.elapsed() > Duration::from_millis(700)) {
                voulu = envoye.take().map(|e| e.1);
            }
            if voulu.is_some() && dernier_envoi.elapsed() > Duration::from_millis(80) {
                let r = voulu.take().unwrap();
                self.envoyer(&format!("REGLER {}", r.ecrire()))?;
                dernier_envoi = Instant::now();
                envoye = Some((dernier_envoi, r));
            }
            if etat.elapsed() > Duration::from_secs(1) {
                etat = Instant::now();
                self.envoyer("ETAT")?;
                if vue.lock().unwrap().reglages.is_none() || reprendre {
                    self.envoyer("LIRE")?;
                }
            }
            // La carte oublie au bout de 30 s : rappelé toutes les 10 s tant que cela dure.
            let n = vue.lock().unwrap().travail;
            if n != travail_dit || travail.elapsed() > Duration::from_secs(10) {
                (travail, travail_dit) = (Instant::now(), n);
                self.envoyer(&format!("TRAVAIL {} {}", n[0], n[1]))?;
            }
            // Les visites changent peu : envoyées quand elles changent, et rappelées chaque minute.
            let v = {
                let v = vue.lock().unwrap();
                // Au démarrage, la carte garde ses derniers chiffres jusqu'à la première lecture.
                (!v.suivi.cle || v.suivi.visites.is_some()).then(|| Visites::commande(v.suivi.visites.as_ref()))
            };
            if let Some(v) = v.filter(|v| *v != visites_dites || visites.elapsed() > Duration::from_secs(60)) {
                self.envoyer(&v)?;
                (visites, visites_dites) = (Instant::now(), v);
            }
            if mesures.elapsed() > Duration::from_secs(1) {
                mesures = Instant::now();
                let m = vue.lock().unwrap().mesures;
                self.envoyer(&m.commande())?;
            }
            if vue.lock().unwrap().fenetre && image.elapsed() > Duration::from_millis(if image_attendue { 600 } else { 70 }) {
                image = Instant::now();
                image_attendue = true;
                self.envoyer("IMAGE")?;
            }
            // L'enregistrement du Wi-Fi occupe la carte environ deux secondes.
            if signe.elapsed() > Duration::from_secs(5) {
                return Ok(());
            }
        }
    }
}

fn ports() -> Vec<String> {
    if let Some(p) = crate::essai("FANAL_SIMU").and_then(|p| p.into_string().ok()) {
        return vec![format!("simu:{p}")];
    }
    let mut v: Vec<String> = serialport::available_ports()
        .unwrap_or_default()
        .into_iter()
        .filter(|p| matches!(&p.port_type, serialport::SerialPortType::UsbPort(u) if PUCES.contains(&u.vid)))
        .map(|p| p.port_name)
        .collect();
    v.sort();
    v
}

pub fn demarrer(vue: Arc<Mutex<Vue>>, dire: impl Fn() + Send + 'static) -> Sender<Demande> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let annoncer = |c: Connexion| {
            let mut v = vue.lock().unwrap();
            if v.connexion != c {
                v.connexion = c;
                drop(v);
                dire();
            }
        };
        // L'appli Streamdeck, tant qu'elle cherche sa carte, prend et relâche le port sans arrêt :
        // on insiste, et on ne le signale que si cela dure.
        let mut refus: Option<Instant> = None;
        // Une carte qui n'est pas la nôtre est laissée tranquille un moment : c'est peut-être le Streamdeck.
        let mut ecartees: HashMap<String, Instant> = HashMap::new();
        loop {
            let liste = ports();
            if liste.is_empty() {
                refus = None;
                annoncer(Connexion::Recherche);
            }
            ecartees.retain(|p, d| liste.contains(p) && d.elapsed() < Duration::from_secs(20));
            for port in liste {
                if ecartees.contains_key(&port) {
                    continue;
                }
                let flux = match Flux::ouvrir(&port) {
                    Ok(f) => f,
                    Err(_) => {
                        if refus.get_or_insert_with(Instant::now).elapsed() > Duration::from_secs(5) {
                            annoncer(Connexion::Occupe(port));
                        }
                        continue;
                    }
                };
                refus = None;
                let mut l = Liaison { flux, recu: vec![] };
                let version = l.bonjour();
                if version != Some(PROTOCOLE) {
                    if version.is_none() {
                        ecartees.insert(port.clone(), Instant::now());
                    }
                    annoncer(if version.is_some() { Connexion::Ancienne(port) } else { Connexion::Muette(port) });
                    if version.is_some() {
                        let _ = l.suivre_ancienne(&vue, &rx, &dire);
                    }
                    continue;
                }
                while rx.try_recv().is_ok() {} // demandes faites sans carte
                vue.lock().unwrap().maj_carte.take_if(|m| m.is_ok());
                annoncer(Connexion::Reliee(port));
                let _ = l.suivre(&vue, &rx, &dire);
                {
                    let mut v = vue.lock().unwrap();
                    v.image = None;
                    v.etat = Etat::default();
                }
                annoncer(Connexion::Recherche);
            }
            std::thread::sleep(Duration::from_millis(150));
        }
    });
    tx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lignes() {
        // Valeurs relevées dans le programme de la carte.
        assert_eq!(ouvrir_ligne(b"#LC OK wifi *0d93\r\n"), Some(("OK".into(), "wifi".into())));
        assert_eq!(ouvrir_ligne(b"bruit#LC OK wifi *0d93\n"), Some(("OK".into(), "wifi".into())));
        for abimee in [&b"#LC OK wifo *0d93\n"[..], b"#LC OK wifi\n", b"\xff\xfe", b"", b"#LC *", b"GitHub : 200"] {
            assert_eq!(ouvrir_ligne(abimee), None);
        }
        assert_eq!(base64(&"A".repeat(1368)).unwrap().len(), 1024);
        assert!(base64("AAAA").is_none() && base64(&"é".repeat(684)).is_none());
    }

    #[test]
    fn base64_aller_retour() {
        assert_eq!(en_base64(b"Fanal"), "RmFuYWw=");
        assert_eq!(en_base64(b"abc"), "YWJj");
    }

    #[test]
    fn etoiles() {
        let mut e = Etoiles(vec![("a/b".into(), 10)]);
        let p = |depot: &str, etoiles, code| Projet { depot: depot.into(), etoiles, code, total: 0 };
        let mut gains = |l: &[Projet]| e.gagnees(l).into_iter().map(|(p, n)| (p.depot, n)).collect::<Vec<_>>();
        assert!(gains(&[p("a/b", 0, 0)]).is_empty()); // pas encore lu : rien à conclure
        assert_eq!(gains(&[p("a/b", 12, 200)]), [("a/b".into(), 2)]);
        assert!(gains(&[p("a/b", 12, 200)]).is_empty());
        assert!(gains(&[p("a/b", 11, 200), p("c/d", 500, 200)]).is_empty()); // une étoile retirée, et un nouveau projet
        assert_eq!(gains(&[p("a/b", 12, 200), p("c/d", 503, 200)]), [("a/b".into(), 1), ("c/d".into(), 3)]);
    }

    /// Dialogue complet avec le vrai code de la carte. FANAL_SIMU : chemin de la simulation.
    #[test]
    fn avec_la_carte_simulee() {
        if std::env::var_os("FANAL_SIMU").is_none() {
            return;
        }
        let vue = Arc::new(Mutex::new(Vue { fenetre: true, persos: [Some(vec![0xFF; 3080]), None], ..Default::default() }));
        let tx = demarrer(vue.clone(), || {});
        let attendre = |quoi: &str, f: &dyn Fn(&Vue) -> bool| {
            let debut = Instant::now();
            while !f(&vue.lock().unwrap()) {
                assert!(debut.elapsed() < Duration::from_secs(6), "sans réponse : {quoi}");
                std::thread::sleep(Duration::from_millis(10));
            }
        };
        attendre("réglages", &|v| v.reglages.is_some() && v.etat.projets.len() == 2 && v.etat.projets[0].total == 1874);
        // La langue de l'appli l'emporte sur celle de la carte, et son personnage remplace Bip : ici, un rectangle plein.
        assert_eq!(vue.lock().unwrap().reglages.as_ref().unwrap().1.langue, 0);
        tx.send(Demande::Ia(0, 3)).unwrap();
        attendre("personnage", &|v| v.image.as_ref().is_some_and(|i| (24..60).all(|y| (6..52).all(|x| i[y / 8 * 128 + x] >> (y % 8) & 1 == 1))));
        // Un troisième projet, introuvable ; puis on n'en garde qu'un, qui a toujours ses chiffres.
        let mut r = vue.lock().unwrap().reglages.clone().unwrap().1;
        r.depots.push("exemple/absent".into());
        tx.send(Demande::Regler(r.clone())).unwrap();
        attendre("projet introuvable", &|v| v.etat.projets.len() == 3 && v.etat.projets[2].code == 404);
        r.depots = vec!["exemple/petit-outil".into()];
        tx.send(Demande::Regler(r)).unwrap();
        attendre("projet restant", &|v| v.etat.projets.len() == 1 && v.etat.projets[0].total == 96 && v.etat.projets[0].etoiles == 27);
        // Mise à jour de la carte, puis image et icône de l'utilisateur.
        assert_eq!(vue.lock().unwrap().etat.version, maj::version_carte());
        tx.send(Demande::Image(Some(vec![0x55; 2048]))).unwrap();
        attendre("image", &|v| v.image.as_ref().is_some_and(|i| i.iter().any(|o| *o != 0)));
        let mut r = vue.lock().unwrap().reglages.clone().unwrap().1;
        for l in 1..=200 {
            r.luminosite = l;
            r.texte = "ça va ?".into();
            tx.send(Demande::Regler(r.clone())).unwrap();
        }
        std::thread::sleep(Duration::from_millis(500));
        tx.send(Demande::Wifi("refus".into(), "motdepasse".into())).unwrap();
        attendre("refus du Wi-Fi", &|v| matches!(v.wifi, Some(Err(_))));
        tx.send(Demande::Defaut).unwrap();
        attendre("valeurs d'origine", &|v| v.reglages.as_ref().is_some_and(|x| x.0 == 2 && x.1.luminosite == 96));
        let avant = maj::CARTE.len();
        tx.send(Demande::MajCarte).unwrap();
        let debut = Instant::now();
        while vue.lock().unwrap().maj_carte != Some(Ok(100)) {
            if let Some(Err(e)) = &vue.lock().unwrap().maj_carte { panic!("{e}"); }
            assert!(debut.elapsed() < Duration::from_secs(90), "mise à jour de {avant} octets trop longue");
            std::thread::sleep(Duration::from_millis(20));
        }
        attendre("retour après la mise à jour", &|v| v.reglages.as_ref().is_some_and(|x| x.0 == 3));
        // La carte simulée s'arrête après l'enregistrement : l'appli doit la retrouver seule.
        tx.send(Demande::Wifi("Maison".into(), "motdepasse".into())).unwrap();
        attendre("Wi-Fi", &|v| v.wifi == Some(Ok(())));
        attendre("reconnexion", &|v| v.reglages.as_ref().is_some_and(|x| x.0 == 4));
    }

    /// Sur une vraie carte branchée en USB, appli fermée : la met à jour, puis lui envoie FANAL_IMAGE si elle est donnée.
    /// cargo test vraie_carte -- --ignored --nocapture
    #[test]
    #[ignore]
    fn vraie_carte() {
        let vue = Arc::new(Mutex::new(Vue { fenetre: true, ..Default::default() }));
        vue.lock().unwrap().logos = crate::ia::PROGRAMMES.map(|(n, id)| crate::image::programme_installe(n, id).and_then(|i| crate::image::icone(&i)));
        let dossier = std::env::var_os("FANAL_PERSONNAGES").map(std::path::PathBuf::from).unwrap_or_default();
        vue.lock().unwrap().persos = ["claude.png", "codex.png"].map(|n| crate::image::personnage(&dossier.join(n)));
        let tx = demarrer(vue.clone(), || {});
        let attendre = |quoi: &str, s: u64, f: &dyn Fn(&Vue) -> bool| {
            let debut = Instant::now();
            while !f(&vue.lock().unwrap()) {
                assert!(debut.elapsed() < Duration::from_secs(s), "sans réponse : {quoi}, {:?}", vue.lock().unwrap().connexion);
                std::thread::sleep(Duration::from_millis(20));
            }
            println!("{quoi} : {:.1} s", debut.elapsed().as_secs_f32());
        };
        attendre("liaison", 15, &|v| v.reglages.is_some() || matches!(v.connexion, Connexion::Ancienne(_)));
        println!("{:?}", vue.lock().unwrap().connexion);
        tx.send(Demande::MajCarte).unwrap();
        attendre("mise à jour", 200, &|v| match &v.maj_carte {
            Some(Err(e)) => panic!("{e}"),
            m => *m == Some(Ok(100)),
        });
        attendre("retour", 30, &|v| matches!(v.connexion, Connexion::Reliee(_)) && v.reglages.is_some() && v.image.is_some() && v.maj_carte.is_none());
        let avant = vue.lock().unwrap().reglages.clone().unwrap().1;
        println!("projets : {:?}", avant.depots);
        attendre("GitHub", 60, &|v| v.etat.projets.iter().all(|p| p.code == 200));
        // FANAL_ESSAI : un projet de plus, le temps de l'essai.
        if let Ok(d) = std::env::var("FANAL_ESSAI") {
            let mut r = avant.clone();
            r.depots.push(d);
            tx.send(Demande::Regler(r.clone())).unwrap();
            attendre("deuxième projet", 40, &|v| v.etat.projets.len() == r.depots.len() && v.etat.projets.iter().all(|p| p.code != 0));   // 301 pour un projet renommé
            println!("{:?}", vue.lock().unwrap().etat.projets);
            tx.send(Demande::Regler(avant.clone())).unwrap();
            attendre("liste d'origine", 5, &|v| v.etat.projets.len() == avant.depots.len() && v.etat.projets.iter().all(|p| p.code == 200) && v.etat.enregistre);
        }
        if let Some(i) = std::env::var_os("FANAL_IMAGE").and_then(|f| ::image::open(f).ok()) {
            tx.send(Demande::Image(Some(crate::image::convertir(&i, &Default::default())))).unwrap();
            tx.send(Demande::Montrer(10)).unwrap();
            std::thread::sleep(Duration::from_secs(6));
        }
        let v = vue.lock().unwrap();
        println!("version {}, {:?}", v.etat.version, v.etat.projets);
    }
}
