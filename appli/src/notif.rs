//! Notification de Windows, par une icône éphémère près de l'horloge.
use windows::core::{w, PCWSTR};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub fn afficher(titre: &str, texte: &str) {
    let (titre, texte) = (titre.to_owned(), texte.to_owned());
    std::thread::spawn(move || unsafe {
        let Ok(fenetre) = CreateWindowExW(Default::default(), w!("STATIC"), w!("Fanal"), WINDOW_STYLE(0), 0, 0, 0, 0, None, None, None, None) else { return };
        let icone = GetModuleHandleW(None).ok().and_then(|m| LoadIconW(Some(m.into()), PCWSTR(std::ptr::without_provenance(1))).ok()).unwrap_or_default();
        let mut n = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: fenetre,
            uID: 7,
            uFlags: NIF_ICON | NIF_INFO | NIF_TIP,
            hIcon: icone,
            dwInfoFlags: NIIF_USER,
            ..Default::default()
        };
        copier(&mut n.szTip, "Monitor Controller");
        copier(&mut n.szInfoTitle, &titre);
        copier(&mut n.szInfo, &texte);
        if Shell_NotifyIconW(NIM_ADD, &n).as_bool() {
            std::thread::sleep(std::time::Duration::from_secs(12));
            let _ = Shell_NotifyIconW(NIM_DELETE, &n);
        }
        let _ = DestroyWindow(fenetre);
    });
}

fn copier(vers: &mut [u16], s: &str) {
    let max = vers.len() - 1;
    for (v, c) in vers[..max].iter_mut().zip(s.encode_utf16()) {
        *v = c;
    }
}
