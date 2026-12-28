//! Copie des réglages de la carte (voir ../../carte/src/reglages.h).

/// Dans l'ordre de la carte : nom français, nom anglais.
pub const PAGES: [(&str, &str); 12] = [
    ("Téléchargements", "Downloads"),
    ("Projet", "Project"),
    ("Par version", "By release"),
    ("Objectif", "Goal"),
    ("Dernière version", "Latest release"),
    ("Message", "Message"),
    ("Températures", "Temperatures"),
    ("Charge", "Load"),
    ("Mémoire", "Memory"),
    ("Visites", "Visits"),
    ("Mon image", "My picture"),
    ("Étoiles", "Stars"),
];
/// Pages qui montrent un projet GitHub.
pub const PAGES_GITHUB: [usize; 6] = [0, 1, 2, 3, 4, 11];
/// Projets suivis au plus (MAX_DEPOTS dans reglages.h).
pub const DEPOTS_MAX: usize = 5;
/// Rang des pages dans l'ordre où la fenêtre les présente.
pub const PAGES_PC: [usize; 3] = [7, 6, 8];
pub const PAGES_PROJET: [usize; 9] = [0, 11, 3, 4, 2, 1, 9, 10, 5];
pub const IMAGE: usize = 10;
pub const VISITES: usize = 9;
pub const MESSAGE: usize = 5;
pub const TRANSITIONS: [(&str, &str); 7] = [("Mélange", "Mix"), ("Blocs", "Blocks"), ("Rideau", "Curtain"), ("Losange", "Diamond"), ("Balayage", "Wipe"), ("Points", "Dots"), ("Aucune", "None")];
/// Dalles prises en charge, dans l'ordre de la carte : nom, puis nombre de lignes.
pub const MODELES: [((&str, &str), usize); 4] = [
    (("0,96 pouce, 128 × 64 (SSD1306)", "0.96 inch, 128 × 64 (SSD1306)"), 64),
    (("1,3 pouce, 128 × 64 (SH1106)", "1.3 inch, 128 × 64 (SH1106)"), 64),
    (("0,91 pouce, 128 × 32 (SSD1306)", "0.91 inch, 128 × 32 (SSD1306)"), 32),
    (("2,42 pouces, 128 × 64 (SSD1309)", "2.42 inch, 128 × 64 (SSD1309)"), 64),
];
/// Couleur des 16 premières lignes, puis des autres.
pub const COULEURS: [((&str, &str), [u8; 3], [u8; 3]); 5] = [
    (("Jaune et bleu", "Yellow and blue"), [0xFF, 0xD6, 0x28], [0x46, 0xAA, 0xFF]),
    (("Bleu", "Blue"), [0x46, 0xAA, 0xFF], [0x46, 0xAA, 0xFF]),
    (("Blanc", "White"), [0xF2, 0xF6, 0xFF], [0xF2, 0xF6, 0xFF]),
    (("Jaune", "Yellow"), [0xFF, 0xD6, 0x28], [0xFF, 0xD6, 0x28]),
    (("Vert", "Green"), [0x5C, 0xF0, 0x7A], [0x5C, 0xF0, 0x7A]),
];

/// « proprietaire/projet » à partir d'un lien GitHub, quelle que soit sa forme.
pub fn depot_depuis(lien: &str) -> Option<String> {
    let l = lien.trim();
    let l = l.strip_prefix("https://").or_else(|| l.strip_prefix("http://")).unwrap_or(l);
    let l = l.strip_prefix("www.").unwrap_or(l);
    let l = l.strip_prefix("github.com/").or_else(|| l.strip_prefix("git@github.com:")).unwrap_or(l);
    let mut m = l.split(['/', '?', '#']);
    let (qui, quoi) = (m.next()?, m.next()?);
    let quoi = quoi.strip_suffix(".git").unwrap_or(quoi);
    let bon = |s: &str| !s.is_empty() && s != "." && s != ".." && s.bytes().all(|o| o.is_ascii_alphanumeric() || b"-_.".contains(&o));
    // Un propriétaire n'a jamais de point dans son nom : c'est alors l'adresse d'un autre site.
    (bon(qui) && !qui.contains(['.', '_']) && bon(quoi) && qui.len() + quoi.len() < 100).then(|| format!("{qui}/{quoi}"))
}

pub const TITRE_MAX: usize = 20;
pub const TEXTE_MAX: usize = 60;

#[derive(Clone, PartialEq, Debug)]
pub struct Reglages {
    pub allume: bool,
    pub luminosite: u8,
    pub retourne: bool,
    pub fete: bool,
    pub paliers: bool,
    pub intervalle: u8,
    pub objectif: u32,
    /// Projets GitHub suivis, « proprietaire/projet ».
    pub depots: Vec<String>,
    /// 0 français, 1 anglais.
    pub langue: u8,
    pub modele: u8,
    pub couleur: u8,
    pub pages: [(bool, u8); 12],
    pub alerte: bool,
    pub seuil: u8,
    /// Une page du projet toutes les « rythme » séries de performances ; 0 : jamais.
    pub rythme: u8,
    /// Rang dans TRANSITIONS.
    pub transition: u8,
    pub passage: u16,
    pub reflets: bool,
    pub vagues: bool,
    pub poussieres: bool,
    pub claude: bool,
    /// Quand il travaille : 0 jamais, 1 par moments, 2 en continu.
    pub travail: u8,
    pub titre: String,
    pub texte: String,
}

impl Reglages {
    /// Lit « nom=valeur nom=valeur… ». Rien si une valeur manque : la carte et l'appli ne se comprennent pas.
    pub fn lire(s: &str) -> Option<Self> {
        let v = |nom: &str| s.split(' ').find_map(|m| m.strip_prefix(nom)?.strip_prefix('='));
        let oui = |nom: &str| v(nom).map(|x| x == "1");
        let mut pages = [(false, 0); 12];
        for (i, p) in pages.iter_mut().enumerate() {
            let (a, d) = v(&format!("p{i}"))?.split_once(',')?;
            *p = (a == "1", d.parse().ok()?);
        }
        Some(Self {
            allume: oui("allume")?,
            luminosite: v("lum")?.parse().ok()?,
            retourne: oui("sens")?,
            fete: oui("fete")?,
            paliers: oui("paliers")?,
            intervalle: v("inter")?.parse().ok()?,
            objectif: v("objectif")?.parse().ok()?,
            depots: v("depot")?.split(',').filter(|d| !d.is_empty()).map(str::to_owned).collect(),
            langue: v("langue")?.parse().ok()?,
            modele: v("modele")?.parse().ok().filter(|m| (*m as usize) < MODELES.len())?,
            couleur: v("couleur")?.parse().ok().filter(|c| (*c as usize) < COULEURS.len())?,
            pages,
            alerte: oui("alerte")?,
            seuil: v("seuil")?.parse().ok()?,
            rythme: v("rythme")?.parse().ok()?,
            transition: v("trans")?.parse().ok().filter(|t| (*t as usize) < TRANSITIONS.len())?,
            passage: v("passage")?.parse().ok()?,
            reflets: oui("reflets")?,
            vagues: oui("vagues")?,
            poussieres: oui("poussieres")?,
            claude: oui("claude")?,
            travail: v("travail")?.parse().ok()?,
            titre: depuis_carte(&depuis_hexa(v("titre")?)?),
            texte: depuis_carte(&depuis_hexa(v("texte")?)?),
        })
    }

    pub fn ecrire(&self) -> String {
        let mut s = format!(
            "allume={} lum={} sens={} fete={} paliers={} inter={} objectif={} alerte={} seuil={} rythme={} trans={} passage={} reflets={} vagues={} poussieres={} claude={} travail={} modele={} couleur={} langue={} depot={}",
            self.allume as u8, self.luminosite, self.retourne as u8, self.fete as u8, self.paliers as u8, self.intervalle, self.objectif, self.alerte as u8, self.seuil, self.rythme,
            self.transition, self.passage, self.reflets as u8, self.vagues as u8, self.poussieres as u8, self.claude as u8, self.travail,
            self.modele, self.couleur, self.langue, self.depots.join(",")
        );
        for (i, (a, d)) in self.pages.iter().enumerate() {
            s += &format!(" p{i}={},{d}", *a as u8);
        }
        s + &format!(" titre={} texte={}", hexa(&vers_carte(&self.titre, TITRE_MAX)), hexa(&vers_carte(&self.texte, TEXTE_MAX)))
    }
}

pub fn hexa(o: &[u8]) -> String {
    o.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn depuis_hexa(s: &str) -> Option<Vec<u8>> {
    if !s.is_ascii() || s.len() % 2 != 0 {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

/// Lettres accentuées présentes dans la police de la carte.
const ACCENTS: [(char, u8); 8] =
    [('é', 0x7F), ('à', 0x80), ('è', 0x81), ('ê', 0x82), ('ç', 0x83), ('ù', 0x84), ('ô', 0x85), ('î', 0x86)];

/// Les autres accents perdent leur accent, et un signe inconnu devient « ? ».
fn vers_carte(s: &str, max: usize) -> Vec<u8> {
    s.chars()
        .map(|c| match c {
            ' '..='~' => c as u8,
            'â' | 'ä' | 'á' => b'a',
            'ë' => b'e',
            'ï' => b'i',
            'ö' | 'ó' => b'o',
            'û' | 'ü' | 'ú' => b'u',
            'ñ' => b'n',
            'É' | 'È' | 'Ê' | 'Ë' => b'E',
            'À' | 'Â' => b'A',
            'Ç' => b'C',
            'Ô' => b'O',
            'Î' => b'I',
            '’' | '‘' => b'\'',
            '«' | '»' | '“' | '”' => b'"',
            '–' | '—' => b'-',
            '\u{a0}' | '\u{202f}' => b' ',
            _ => ACCENTS.iter().find(|a| a.0 == c).map_or(b'?', |a| a.1),
        })
        .take(max)
        .collect()
}

fn depuis_carte(o: &[u8]) -> String {
    o.iter().map(|&x| ACCENTS.iter().find(|a| a.1 == x).map_or(if x.is_ascii() { x as char } else { '?' }, |a| a.0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIGNE: &str = "allume=1 lum=96 sens=0 fete=1 paliers=1 inter=5 objectif=0 alerte=1 seuil=88 rythme=4 trans=0 passage=450 reflets=1 vagues=1 poussieres=1 claude=1 travail=1 modele=0 couleur=0 langue=0 depot=exemple/mon-projet,exemple/autre p0=1,14 p1=1,9 p2=1,10 p3=1,7 p4=1,7 p5=0,10 p6=1,10 p7=1,12 p8=1,8 p9=1,10 p10=1,12 p11=1,9 titre= texte=";

    #[test]
    fn liens() {
        for l in ["https://github.com/rust-lang/rust", "github.com/rust-lang/rust.git", " rust-lang/rust ", "https://www.github.com/rust-lang/rust/releases?x=1#y", "git@github.com:rust-lang/rust.git"] {
            assert_eq!(depot_depuis(l).as_deref(), Some("rust-lang/rust"), "{l}");
        }
        for l in ["", "rust", "https://github.com/rust-lang", "https://github.com/", "a b/c", "../x", "https://exemple.com/a/b c"] {
            assert_eq!(depot_depuis(l), None, "{l}");
        }
    }

    #[test]
    fn aller_retour() {
        let mut r = Reglages::lire(LIGNE).unwrap();
        assert_eq!(r.ecrire(), LIGNE);
        assert_eq!(r.depots.len(), 2);
        assert!(Reglages::lire(&LIGNE.replace("exemple/mon-projet,exemple/autre", "")).unwrap().depots.is_empty());
        r.titre = "Été à Noël".into();
        r.texte = "ça marche = 100 %".into();
        let lu = Reglages::lire(&r.ecrire()).unwrap();
        assert_eq!(lu.titre, "Eté à Noel");
        assert_eq!(lu.texte, r.texte);
    }

    #[test]
    fn textes_trop_longs_et_lignes_abimees() {
        let mut r = Reglages::lire(LIGNE).unwrap();
        r.texte = "é".repeat(200);
        assert_eq!(Reglages::lire(&r.ecrire()).unwrap().texte.chars().count(), TEXTE_MAX);
        assert!(Reglages::lire("allume=1 lum=96").is_none());
        assert!(Reglages::lire(&LIGNE.replace("lum=96", "lum=x")).is_none());
        assert!(depuis_hexa("é1").is_none() && depuis_hexa("abc").is_none());
    }
}
