//! Performances du PC : charge, températures et mémoire du processeur (CPU) et de la carte graphique (GPU).
//!
//! - GPU NVIDIA : nvml.dll, fournie avec le pilote.
//! - Température du CPU : Windows ne la donne pas. Elle est lue dans LibreHardwareMonitor, si ce logiciel tourne
//!   avec son serveur local (port 8085), ou dans Core Temp. Sinon elle reste inconnue, jamais inventée.
use std::ffi::c_void;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::{Duration, Instant};
use windows::core::w;
use windows::Win32::Foundation::{CloseHandle, FILETIME};
use windows::Win32::System::Memory::{MapViewOfFile, OpenFileMappingW, UnmapViewOfFile, FILE_MAP_READ};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Mesures {
    pub cpu: Option<u8>,
    pub gpu: Option<u8>,
    pub usage_cpu: Option<u8>,
    pub usage_gpu: Option<u8>,
    /// Mémoire utilisée et totale, en octets.
    pub ram: Option<(u64, u64)>,
    pub vram: Option<(u64, u64)>,
    /// Carte graphique : consommation en watts et ventilateur en %.
    pub watts: Option<u32>,
    pub ventilo: Option<u32>,
    /// Logiciel qui a donné la température du CPU.
    pub source: Option<&'static str>,
}

impl Mesures {
    pub fn commande(&self) -> String {
        let n = |v: Option<u8>| v.map_or(-1, i32::from);
        let m = |v: Option<(u64, u64)>| v.map_or("-1 -1".into(), |(u, t)| format!("{} {}", dixiemes(u), dixiemes(t)));
        let g = |v: Option<u32>| v.map_or(-1, i64::from);
        format!(
            "MESURES {} {} {} {} {} {} {} {}",
            n(self.cpu), n(self.gpu), n(self.usage_cpu), n(self.usage_gpu), m(self.ram), m(self.vram), g(self.watts), g(self.ventilo)
        )
    }
}

/// Octets en dixièmes de Go.
pub fn dixiemes(o: u64) -> u64 {
    (o * 10 + (1 << 29)) >> 30
}

/// Une température plausible, ou rien.
fn plausible(t: f32) -> Option<u8> {
    (t > 0.0 && t < 130.0).then_some(t.round() as u8)
}

struct Nvidia {
    dll: libloading::Library,
    carte: *mut c_void,
}

impl Nvidia {
    fn ouvrir() -> Option<Self> {
        // Chemin complet : une fausse DLL posée à côté de l'appli ne peut pas être chargée à la place.
        let chemin = format!("{}\\System32\\nvml.dll", std::env::var("SystemRoot").ok()?);
        unsafe {
            let dll = libloading::Library::new(chemin).ok()?;
            let init: libloading::Symbol<unsafe extern "C" fn() -> i32> = dll.get(b"nvmlInit_v2\0").ok()?;
            if init() != 0 {
                return None;
            }
            let mut carte = std::ptr::null_mut();
            let trouver: libloading::Symbol<unsafe extern "C" fn(u32, *mut *mut c_void) -> i32> =
                dll.get(b"nvmlDeviceGetHandleByIndex_v2\0").ok()?;
            if trouver(0, &mut carte) != 0 {
                return None;
            }
            Some(Self { dll, carte })
        }
    }

    /// Un nombre demandé au pilote ; rien si cette carte ne le connaît pas.
    unsafe fn nombre(&self, fonction: &[u8]) -> Option<u32> {
        let f: libloading::Symbol<unsafe extern "C" fn(*mut c_void, *mut u32) -> i32> = self.dll.get(fonction).ok()?;
        let mut v = 0;
        (f(self.carte, &mut v) == 0).then_some(v)
    }

    /// Complète les mesures. Faux si la carte ne répond plus (pilote mis à jour, par exemple).
    fn lire(&self, m: &mut Mesures) -> bool {
        unsafe {
            let Ok(temperature) = self.dll.get::<unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> i32>(b"nvmlDeviceGetTemperature\0") else {
                return false;
            };
            let mut t = 0;
            if temperature(self.carte, 0, &mut t) != 0 {
                return false;
            }
            m.gpu = plausible(t as f32);
            if let Ok(f) = self.dll.get::<unsafe extern "C" fn(*mut c_void, *mut [u32; 2]) -> i32>(b"nvmlDeviceGetUtilizationRates\0") {
                let mut u = [0; 2];
                m.usage_gpu = (f(self.carte, &mut u) == 0).then_some(u[0].min(100) as u8);
            }
            if let Ok(f) = self.dll.get::<unsafe extern "C" fn(*mut c_void, *mut [u64; 3]) -> i32>(b"nvmlDeviceGetMemoryInfo\0") {
                let mut o = [0; 3]; // totale, libre, utilisée
                m.vram = (f(self.carte, &mut o) == 0).then_some((o[2], o[0]));
            }
            m.watts = self.nombre(b"nvmlDeviceGetPowerUsage\0").map(|mw| (mw + 500) / 1000);
            m.ventilo = self.nombre(b"nvmlDeviceGetFanSpeed\0");
        }
        true
    }
}

fn memoire() -> Option<(u64, u64)> {
    let mut e = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    unsafe { GlobalMemoryStatusEx(&mut e) }.ok()?;
    Some((e.ullTotalPhys - e.ullAvailPhys, e.ullTotalPhys))
}

/// Température du CPU dans la réponse de LibreHardwareMonitor.
fn dans_lhm(json: &str) -> Option<u8> {
    fn parcourir(n: &serde_json::Value, meilleur: &mut Option<(u8, u8)>) {
        let texte = |k: &str| n.get(k).and_then(|v| v.as_str()).unwrap_or("");
        let id = texte("SensorId");
        if (id.starts_with("/amdcpu/") || id.starts_with("/intelcpu/")) && id.contains("/temperature/") {
            let nombre: String =
                texte("Value").chars().map(|c| if c == ',' { '.' } else { c }).take_while(|c| c.is_ascii_digit() || *c == '.').collect();
            let fahrenheit = texte("Value").contains('F');
            if let Some(t) = nombre.parse::<f32>().ok().and_then(|t| plausible(if fahrenheit { (t - 32.0) / 1.8 } else { t })) {
                let nom = texte("Text");
                // La mesure d'ensemble d'abord ; à défaut, le plus chaud des autres capteurs.
                let rang = if nom.contains("Tctl") || nom.contains("Package") { 2 } else if nom == "Core (Tdie)" { 3 } else { 0 };
                if !nom.contains("Distance") && meilleur.is_none_or(|m| (rang, t) > m) {
                    *meilleur = Some((rang, t));
                }
            }
        }
        for e in n.get("Children").and_then(|c| c.as_array()).into_iter().flatten() {
            parcourir(e, meilleur);
        }
    }
    let mut meilleur = None;
    parcourir(&serde_json::from_str(json).ok()?, &mut meilleur);
    meilleur.map(|m| m.1)
}

/// N'interroge que ce PC (127.0.0.1).
fn lire_lhm(port: u16) -> Option<u8> {
    let adresse = SocketAddr::from(([127, 0, 0, 1], port));
    for hote in ["localhost", "127.0.0.1"] {
        let mut t = TcpStream::connect_timeout(&adresse, Duration::from_millis(300)).ok()?;
        t.set_read_timeout(Some(Duration::from_millis(800))).ok()?;
        t.write_all(format!("GET /data.json HTTP/1.0\r\nHost: {hote}:{port}\r\nConnection: close\r\n\r\n").as_bytes()).ok()?;
        let mut o = vec![];
        let _ = t.take(4 * 1024 * 1024).read_to_end(&mut o);
        let s = String::from_utf8_lossy(&o);
        // Du premier « { » au dernier « } » : les en-têtes sont écartés.
        let (Some(a), Some(b)) = (s.find('{'), s.rfind('}')) else { continue };
        if let Some(v) = s.get(a..=b).and_then(dans_lhm) {
            return Some(v);
        }
    }
    None
}

/// Mémoire partagée publiée par Core Temp (structure documentée par son auteur).
#[repr(C)]
#[derive(Clone, Copy)]
struct CoreTemp {
    charge: [u32; 256],
    tj_max: [u32; 128],
    coeurs: u32,
    processeurs: u32,
    temperatures: [f32; 256],
    tension: f32,
    vitesse: f32,
    bus: f32,
    multiplicateur: f32,
    nom: [u8; 100],
    fahrenheit: u8,
    ecart: u8,
}

fn dans_core_temp(c: &CoreTemp) -> Option<u8> {
    let n = (c.coeurs.saturating_mul(c.processeurs.max(1)) as usize).min(256);
    (0..n)
        .filter_map(|i| {
            let t = c.temperatures[i];
            let t = if c.ecart != 0 { c.tj_max[(i / c.coeurs.max(1) as usize).min(127)] as f32 - t } else { t };
            plausible(if c.fahrenheit != 0 { (t - 32.0) / 1.8 } else { t })
        })
        .max()
}

fn lire_core_temp() -> Option<u8> {
    unsafe {
        let m = OpenFileMappingW(FILE_MAP_READ.0, false, w!("CoreTempMappingObject")).ok()?;
        let vue = MapViewOfFile(m, FILE_MAP_READ, 0, 0, size_of::<CoreTemp>());
        let c = (!vue.Value.is_null()).then(|| std::ptr::read_unaligned(vue.Value as *const CoreTemp));
        if c.is_some() {
            let _ = UnmapViewOfFile(vue);
        }
        let _ = CloseHandle(m);
        dans_core_temp(&c?)
    }
}

/// Temps passé au repos et temps total depuis le démarrage.
fn temps_cpu() -> Option<(u64, u64)> {
    let (mut repos, mut noyau, mut utilisateur) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
    unsafe { GetSystemTimes(Some(&mut repos), Some(&mut noyau), Some(&mut utilisateur)) }.ok()?;
    let n = |f: FILETIME| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64;
    Some((n(repos), n(noyau) + n(utilisateur))) // le temps « noyau » compte aussi le repos
}

pub struct Capteurs {
    nvidia: Option<Nvidia>,
    essai_nvidia: Option<Instant>,
    essai_lhm: Option<Instant>,
    avant: Option<(u64, u64)>,
}

impl Capteurs {
    pub fn new() -> Self {
        Self { nvidia: None, essai_nvidia: None, essai_lhm: None, avant: temps_cpu() }
    }

    pub fn lire(&mut self) -> Mesures {
        let attendre = |d: Option<Instant>, s| d.is_some_and(|d| d.elapsed() < Duration::from_secs(s));
        let mut m = Mesures::default();
        if self.nvidia.is_none() && !attendre(self.essai_nvidia, 60) {
            self.essai_nvidia = Some(Instant::now());
            self.nvidia = Nvidia::ouvrir();
        }
        if self.nvidia.as_ref().is_some_and(|n| !n.lire(&mut m)) {
            self.nvidia = None;
        }
        m.ram = memoire();
        if let Some(t) = lire_core_temp() {
            (m.cpu, m.source) = (Some(t), Some("Core Temp"));
        } else if !attendre(self.essai_lhm, 10) {
            match lire_lhm(8085) {
                Some(t) => (m.cpu, m.source) = (Some(t), Some("LibreHardwareMonitor")),
                None => self.essai_lhm = Some(Instant::now()),
            }
        }
        let maintenant = temps_cpu();
        if let (Some(a), Some(b)) = (self.avant, maintenant) {
            let total = b.1.saturating_sub(a.1);
            if total > 0 {
                m.usage_cpu = Some((100 - (b.0.saturating_sub(a.0) * 100 / total).min(100)) as u8);
            }
        }
        self.avant = maintenant;
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LHM: &str = r#"{"id":0,"Text":"Sensor","Children":[{"Text":"PC","Children":[
        {"Text":"AMD Ryzen 5 5500","Children":[{"Text":"Temperatures","Children":[
            {"Text":"Core (Tctl/Tdie)","Value":"47,6 °C","SensorId":"/amdcpu/0/temperature/2","Children":[]},
            {"Text":"CCD1 (Tdie)","Value":"59.0 °C","SensorId":"/amdcpu/0/temperature/3","Children":[]}]},
          {"Text":"Load","Children":[{"Text":"CPU Total","Value":"12.0 %","SensorId":"/amdcpu/0/load/0","Children":[]}]}]},
        {"Text":"GTX 1080","Children":[{"Text":"GPU Core","Value":"99.0 °C","SensorId":"/gpu-nvidia/0/temperature/0","Children":[]}]}]}]}"#;

    #[test]
    fn libre_hardware_monitor() {
        assert_eq!(dans_lhm(LHM), Some(48));
        assert_eq!(dans_lhm(&LHM.replace("Core (Tctl/Tdie)", "CCD2")), Some(59));
        assert_eq!(dans_lhm(&LHM.replace("47,6 °C", "0,0 °C").replace("59.0 °C", "-")), None);
        assert_eq!(dans_lhm("<html>"), None);
    }

    #[test]
    fn serveur_local() {
        let e = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = e.local_addr().unwrap().port();
        std::thread::spawn(move || {
            let (mut t, _) = e.accept().unwrap();
            let _ = t.read(&mut [0; 512]);
            let _ = write!(t, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n{LHM}");
        });
        assert_eq!(lire_lhm(port), Some(48));
    }

    #[test]
    fn core_temp() {
        assert_eq!(size_of::<CoreTemp>(), 2688);
        let mut c: CoreTemp = unsafe { std::mem::zeroed() };
        assert_eq!(dans_core_temp(&c), None);
        (c.coeurs, c.processeurs, c.temperatures[0], c.temperatures[1]) = (2, 1, 41.0, 44.4);
        assert_eq!(dans_core_temp(&c), Some(44));
        (c.ecart, c.tj_max[0]) = (1, 90);
        assert_eq!(dans_core_temp(&c), Some(49));
    }

    #[test]
    fn ce_pc() {
        let mut c = Capteurs::new();
        std::thread::sleep(Duration::from_millis(300));
        let m = c.lire();
        println!("{m:?} -> {}", m.commande());
        assert!(m.usage_cpu.is_some_and(|u| u <= 100));
        assert_eq!(m.cpu.is_some(), m.source.is_some());
        assert!(m.ram.is_some_and(|(u, t)| u > 0 && u < t));
    }

    #[test]
    fn commande() {
        let go = 1u64 << 30;
        let m = Mesures { gpu: Some(38), usage_cpu: Some(7), ram: Some((go * 128 / 10, go * 32)), watts: Some(45), ..Default::default() };
        assert_eq!(m.commande(), "MESURES -1 38 7 -1 128 320 -1 -1 45 -1");
    }
}
