//! Demandes HTTPS par WinHTTP, fourni avec Windows : ses certificats et son proxy sont donc ceux du système.
use std::ffi::c_void;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Networking::WinHttp::*;

struct Poignee(*mut c_void);
impl Poignee {
    fn nouvelle(p: *mut c_void) -> Result<Self, String> {
        if p.is_null() { Err(t!("connexion impossible", "cannot connect").into()) } else { Ok(Self(p)) }
    }
}
impl Drop for Poignee {
    fn drop(&mut self) {
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

pub struct Demande<'a> {
    pub hote: &'a str,
    pub chemin: &'a str,
    pub cle: Option<&'a str>,
    pub corps: Option<&'a str>,
    /// Une clé ne doit jamais suivre une redirection vers un autre serveur.
    pub redirections: bool,
    pub max: usize,
}

/// Renvoie le code HTTP et le contenu. `avance` reçoit les octets lus et le total annoncé (0 si inconnu).
pub fn demander(d: &Demande, avance: &mut dyn FnMut(usize, usize)) -> Result<(u32, Vec<u8>), String> {
    let rate = |_| tf!("{} est injoignable", "{} cannot be reached", d.hote);
    unsafe {
        let session = Poignee::nouvelle(WinHttpOpen(w!("Fanal"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0))?;
        WinHttpSetTimeouts(session.0, 10_000, 10_000, 15_000, 30_000).map_err(rate)?;
        let hote = Poignee::nouvelle(WinHttpConnect(session.0, &HSTRING::from(d.hote), 443, 0))?;
        let verbe = if d.corps.is_some() { w!("POST") } else { w!("GET") };
        let r = Poignee::nouvelle(WinHttpOpenRequest(
            hote.0, verbe, &HSTRING::from(d.chemin), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), WINHTTP_FLAG_SECURE,
        ))?;
        let politique = if d.redirections && d.cle.is_none() { WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP } else { WINHTTP_OPTION_REDIRECT_POLICY_NEVER };
        WinHttpSetOption(Some(r.0), WINHTTP_OPTION_REDIRECT_POLICY, Some(&politique.to_ne_bytes())).map_err(rate)?;
        let mut entetes = String::from("Accept: application/json, application/octet-stream\r\n");
        if let Some(c) = d.cle {
            entetes += &format!("Authorization: Bearer {c}\r\n");
        }
        if d.corps.is_some() {
            entetes += "Content-Type: application/json\r\n";
        }
        let entetes: Vec<u16> = entetes.encode_utf16().collect();
        let c = d.corps.unwrap_or("").as_bytes();
        WinHttpSendRequest(r.0, Some(&entetes), (!c.is_empty()).then_some(c.as_ptr() as *const c_void), c.len() as u32, c.len() as u32, 0).map_err(rate)?;
        WinHttpReceiveResponse(r.0, std::ptr::null_mut()).map_err(rate)?;
        let nombre = |quoi: u32| {
            let (mut n, mut taille) = (0u32, 4u32);
            WinHttpQueryHeaders(r.0, quoi | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&mut n as *mut u32 as *mut c_void), &mut taille, std::ptr::null_mut()).ok().map(|_| n)
        };
        let statut = nombre(WINHTTP_QUERY_STATUS_CODE).ok_or(t!("réponse illisible", "unreadable answer"))?;
        let total = nombre(WINHTTP_QUERY_CONTENT_LENGTH).unwrap_or(0) as usize;
        let mut o = vec![];
        let mut t = [0u8; 16384];
        loop {
            let mut n = 0;
            WinHttpReadData(r.0, t.as_mut_ptr() as *mut c_void, t.len() as u32, &mut n).map_err(rate)?;
            if n == 0 {
                return Ok((statut, o));
            }
            o.extend(&t[..n as usize]);
            if o.len() > d.max {
                return Err(t!("réponse anormalement grosse", "unexpectedly large answer").into());
            }
            avance(o.len(), total);
        }
    }
}
