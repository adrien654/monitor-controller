//! Images pour une dalle en deux couleurs : celle de l'utilisateur, et l'icône des assistants installés.
use image::{imageops, DynamicImage, GrayImage, RgbaImage};

#[derive(Clone, PartialEq)]
pub struct Reglage {
    /// 0,3 (sombre) à 3 (clair).
    pub clarte: f32,
    /// Part de contraste local : fait ressortir les détails des zones sombres ou claires.
    pub details: f32,
    pub inverser: bool,
}

impl Default for Reglage {
    fn default() -> Self {
        Self { clarte: 1.2, details: 0.3, inverser: false }
    }
}

const COTE: u32 = 512;
pub const POINTS: usize = 128;

/// Maximum ou minimum glissant sur un carré de 15 points.
fn etendre(g: &GrayImage, max: bool) -> GrayImage {
    let mieux = |a: u8, b: u8| if max { a.max(b) } else { a.min(b) };
    let passe = |g: &GrayImage, dx: i64, dy: i64| {
        let (l, h) = (g.width() as i64, g.height() as i64);
        GrayImage::from_fn(g.width(), g.height(), |x, y| {
            let v = (-7..=7i64).map(|k| g.get_pixel((x as i64 + k * dx).clamp(0, l - 1) as u32, (y as i64 + k * dy).clamp(0, h - 1) as u32)[0]).reduce(mieux);
            image::Luma([v.unwrap()])
        })
    };
    passe(&passe(g, 1, 0), 0, 1)
}

/// 128 x 128 points, 8 par octet, de gauche à droite. L'image n'est pas redessinée : contraste, puis trame.
pub fn convertir(im: &DynamicImage, r: &Reglage) -> Vec<u8> {
    let c = im.width().min(im.height());
    let carre = im.crop_imm((im.width() - c) / 2, (im.height() - c) / 2, c, c);
    // Une image transparente est posée sur du noir.
    let rgba = carre.resize_exact(COTE, COTE, imageops::FilterType::Triangle).to_rgba8();
    let g = GrayImage::from_fn(COTE, COTE, |x, y| {
        let p = rgba.get_pixel(x, y).0;
        image::Luma([((p[0] as f32 * 0.299 + p[1] as f32 * 0.587 + p[2] as f32 * 0.114) * p[3] as f32 / 255.0) as u8])
    });
    let g = imageops::blur(&g, 1.2);
    let fond = imageops::resize(&imageops::resize(&g, 8, 8, imageops::FilterType::Triangle), COTE, COTE, imageops::FilterType::CatmullRom);
    let mut s = GrayImage::from_fn(COTE, COTE, |x, y| {
        let (p, f) = (g.get_pixel(x, y)[0] as f32, fond.get_pixel(x, y)[0] as f32);
        let v = (1.0 - r.details) * p / 255.0 + r.details * (0.5 + (p - f) / 150.0).clamp(0.0, 1.0);
        image::Luma([(255.0 * v.clamp(0.0, 1.0).powf(1.0 / r.clarte)) as u8])
    });
    // Étire les niveaux, en ignorant les 2 % extrêmes de chaque côté.
    let mut histo = [0u32; 256];
    s.pixels().for_each(|p| histo[p[0] as usize] += 1);
    let seuil = COTE * COTE / 50;
    let borne = |ordre: &mut dyn Iterator<Item = usize>| {
        let mut n = 0;
        for i in ordre {
            n += histo[i];
            if n > seuil { return i as f32; }
        }
        0.0
    };
    let (bas, haut) = (borne(&mut (0..256)), borne(&mut (0..256).rev()));
    if haut > bas {
        s.pixels_mut().for_each(|p| p[0] = ((p[0] as f32 - bas) * 255.0 / (haut - bas)).clamp(0.0, 255.0) as u8);
    }
    // Les traits fins et sombres survivraient mal à la réduction : on les renforce.
    let ferme = etendre(&etendre(&s, true), false);
    s.enumerate_pixels_mut().for_each(|(x, y, p)| {
        let creux = ferme.get_pixel(x, y)[0].saturating_sub(p[0]);
        if creux > 40 { p[0] = p[0].saturating_sub(creux); }
    });
    // Réduction par moyenne, puis diffusion d'erreur d'Atkinson.
    let mut v = vec![[0f32; POINTS]; POINTS];
    for (y, l) in v.iter_mut().enumerate() {
        for (x, p) in l.iter_mut().enumerate() {
            let somme: u32 = (0..16).map(|k| s.get_pixel(x as u32 * 4 + k % 4, y as u32 * 4 + k / 4)[0] as u32).sum();
            *p = somme as f32 / 16.0;
            if r.inverser { *p = 255.0 - *p; }
        }
    }
    let mut o = vec![0u8; 2048];
    for y in 0..POINTS {
        for x in 0..POINTS {
            let allume = v[y][x] > 127.0;
            if allume { o[y * 16 + x / 8] |= 1 << (x % 8); }
            let e = (v[y][x] - if allume { 255.0 } else { 0.0 }) / 8.0;
            for (dx, dy) in [(1i32, 0), (2, 0), (-1, 1), (0, 1), (1, 1), (0, 2)] {
                let (a, b) = (x as i32 + dx, y + dy);
                if (0..POINTS as i32).contains(&a) && b < POINTS { v[b][a as usize] += e; }
            }
        }
    }
    o
}

pub fn allume(o: &[u8], x: usize, y: usize) -> bool {
    o[y * 16 + x / 8] >> (x % 8) & 1 == 1
}

/// Icône ramenée à 40 x 40 points : la forme est ce qui se détache de la couleur de fond, unie ou transparente.
pub fn icone(im: &RgbaImage) -> Option<Vec<u8>> {
    let n = (im.width() * im.height()) as usize;
    let vides = im.pixels().filter(|p| p[3] < 128).count();
    let mut couleurs = std::collections::HashMap::new();
    im.pixels().filter(|p| p[3] >= 128).for_each(|p| *couleurs.entry([p[0] >> 4, p[1] >> 4, p[2] >> 4]).or_insert(0usize) += 1);
    let (fond, compte) = couleurs.iter().max_by_key(|c| *c.1)?;
    // Fond transparent : la forme est tout ce qui est opaque. Sinon la couleur la plus présente est le fond.
    let transparent = vides * 100 > n * 45;
    let ecart = |p: &image::Rgba<u8>| (0..3).map(|i| (p[i] as i32 - (fond[i] as i32 * 16 + 8)).abs()).sum::<i32>();
    let forme = |x: u32, y: u32| {
        let p = im.get_pixel(x, y);
        p[3] >= 128 && (transparent || ecart(p) > 110)
    };
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    for (x, y, _) in im.enumerate_pixels() {
        if forme(x, y) { (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y)); }
    }
    if x0 > x1 || *compte == 0 { return None; }
    let (l, h) = ((x1 - x0 + 1) as f32, (y1 - y0 + 1) as f32);
    let pas = l.max(h) / 40.0;
    let (ox, oy) = (x0 as f32 - (40.0 * pas - l) / 2.0, y0 as f32 - (40.0 * pas - h) / 2.0);
    let mut o = vec![0u8; 200];
    for y in 0..40 {
        for x in 0..40 {
            let pris = (0..16).filter(|k| {
                let a = ox + (x as f32 + (k % 4) as f32 / 4.0 + 0.125) * pas;
                let b = oy + (y as f32 + (k / 4) as f32 / 4.0 + 0.125) * pas;
                a >= 0.0 && b >= 0.0 && (a as u32) < im.width() && (b as u32) < im.height() && forme(a as u32, b as u32)
            }).count();
            if pris >= 8 { o[y * 5 + x / 8] |= 1 << (x % 8); }
        }
    }
    Some(o)
}

/// Octets d'une pose de personnage, 56 x 44 points, et nombre de poses.
pub const POSE: usize = 308;
pub const POSES: usize = 10;

/// Personnage à la place de Bip : une image de 560 x 44 points, ses dix poses côte à côte, clair sur fond sombre ou transparent.
pub fn personnage(fichier: &std::path::Path) -> Option<Vec<u8>> {
    let im = image::open(fichier).ok()?.to_rgba8();
    if im.dimensions() != (56 * POSES as u32, 44) {
        return None;
    }
    let mut o = vec![0u8; POSE * POSES];
    for (x, y, p) in im.enumerate_pixels() {
        if p[3] > 127 && p[0] as u32 + p[1] as u32 + p[2] as u32 > 384 {
            let (pose, x) = (x as usize / 56, x as usize % 56);
            o[pose * POSE + y as usize * 7 + x / 8] |= 1 << (x % 8);
        }
    }
    Some(o)
}

/// Icône d'un programme installé, telle que Windows l'affiche dans le menu Démarrer. Rien n'est livré avec l'appli.
/// `id` : début de l'identifiant du programme, plus sûr que son nom, qui peut changer.
pub fn programme_installe(nom: &str, id: &str) -> Option<RgbaImage> {
    use windows::core::{w, Interface};
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::Graphics::Gdi::*;
    use windows::Win32::System::Com::*;
    use windows::Win32::UI::Shell::*;
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let dossier: IShellItem = SHCreateItemFromParsingName(w!("shell:AppsFolder"), None).ok()?;
        let liste: IEnumShellItems = dossier.BindToHandler(None, &BHID_EnumItems).ok()?;
        loop {
            let mut un = [None];
            let mut lus = 0;
            if liste.Next(&mut un, Some(&mut lus)).is_err() || lus == 0 { return None; }
            let e = un[0].take()?;
            let lire = |genre| {
                e.GetDisplayName(genre).ok().map(|t| {
                    let s = t.to_string().unwrap_or_default();
                    CoTaskMemFree(Some(t.0 as *const _));
                    s
                }).unwrap_or_default()
            };
            if !lire(SIGDN_NORMALDISPLAY).eq_ignore_ascii_case(nom) && !lire(SIGDN_PARENTRELATIVEPARSING).starts_with(id) { continue; }
            let f: IShellItemImageFactory = e.cast().ok()?;
            let b = f.GetImage(SIZE { cx: 160, cy: 160 }, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK).ok()?;
            let mut infos = BITMAP::default();
            GetObjectW(b.into(), size_of::<BITMAP>() as i32, Some(&mut infos as *mut _ as *mut _));
            let (l, h) = (infos.bmWidth, infos.bmHeight.abs());
            let mut o = vec![0u8; (l * h * 4) as usize];
            let mut bi = BITMAPINFO::default();
            bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: l, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() };
            let dc = CreateCompatibleDC(None);
            let lignes = GetDIBits(dc, b, 0, h as u32, Some(o.as_mut_ptr() as *mut _), &mut bi, DIB_RGB_COLORS);
            let _ = DeleteDC(dc);
            let _ = DeleteObject(b.into());
            if lignes == 0 { return None; }
            o.chunks_exact_mut(4).for_each(|p| p.swap(0, 2));
            return RgbaImage::from_raw(l as u32, h as u32, o);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversion() {
        let im = DynamicImage::ImageLuma8(GrayImage::from_fn(300, 200, |x, _| image::Luma([if x < 150 { 0 } else { 255 }])));
        let o = convertir(&im, &Reglage::default());
        assert_eq!(o.len(), 2048);
        // Part de points allumés dans une moitié : la trame en laisse toujours quelques-uns.
        let part = |o: &[u8], x0: usize| (0..60 * 128).filter(|k| allume(o, x0 + k % 60, k / 60)).count() * 100 / (60 * 128);
        assert!(part(&o, 0) < 20 && part(&o, 68) > 95);
        let o = convertir(&im, &Reglage { inverser: true, ..Default::default() });
        assert!(part(&o, 0) > 80 && part(&o, 68) < 5);
    }

    #[test]
    fn personnages() {
        let f = std::env::temp_dir().join(format!("fanal-perso-{}.png", std::process::id()));
        // Un seul point clair : pose 3, colonne 9, ligne 2.
        RgbaImage::from_fn(560, 44, |x, y| image::Rgba(if (x, y) == (3 * 56 + 9, 2) { [255, 255, 255, 255] } else { [0, 0, 0, 0] })).save(&f).unwrap();
        let o = personnage(&f).unwrap();
        assert_eq!((o.len(), o.iter().filter(|x| **x != 0).count(), o[3 * POSE + 2 * 7 + 1]), (3080, 1, 2));
        RgbaImage::new(100, 44).save(&f).unwrap();
        assert!(personnage(&f).is_none());
        let _ = std::fs::remove_file(f);
    }

    #[test]
    fn icones() {
        // Un disque blanc sur une plaque orange, puis le même sur fond transparent.
        for plaque in [[220, 120, 80, 255], [0, 0, 0, 0]] {
            let im = RgbaImage::from_fn(100, 100, |x, y| image::Rgba(if (x as i32 - 50).pow(2) + (y as i32 - 50).pow(2) < 900 { [255; 4] } else { plaque }));
            let o = icone(&im).unwrap();
            let p = |x: usize, y: usize| o[y * 5 + x / 8] >> (x % 8) & 1 == 1;
            assert!(p(20, 20) && p(20, 1) && !p(1, 1) && !p(38, 38));
        }
        assert!(icone(&RgbaImage::new(10, 10)).is_none());
    }
}

/// Montre les icônes trouvées sur ce PC : cargo test icones_du_pc -- --nocapture
#[cfg(test)]
#[test]
fn icones_du_pc() {
    for (nom, id) in crate::ia::PROGRAMMES {
        let Some(o) = programme_installe(nom, id).and_then(|i| icone(&i)) else { println!("{nom} : absent"); continue };
        println!("{nom} : trouvé, {} points", o.iter().map(|o| o.count_ones()).sum::<u32>());
        if let Some(d) = std::env::var_os("FANAL_ICONES") { std::fs::write(std::path::Path::new(&d).join(format!("{nom}.bin")), &o).unwrap(); }
    }
}
