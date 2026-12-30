// Redimensionamento e cache em disco de miniaturas para reduzir RAM/VRAM no WebView2
use image::{codecs::jpeg::JpegEncoder, imageops::FilterType, ImageFormat};
use std::{
    fs,
    io::Cursor,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

const CACHE_MAX_ARQUIVOS: usize = 500;
const CACHE_ALVO_ARQUIVOS: usize = 350;

fn cache_dir() -> PathBuf {
    PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("biblioteca-jogos-thumbs")
}

fn fnv1a_64(data: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in data {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn eh_animada(raw: &[u8]) -> Option<&'static str> {
    if raw.starts_with(b"GIF8") {
        return Some("image/gif");
    }
    if raw.len() >= 12 && &raw[0..4] == b"RIFF" && &raw[8..12] == b"WEBP" {
        let fim = raw.len().min(64);
        if raw[..fim].windows(4).any(|w| w == b"ANIM") {
            return Some("image/webp");
        }
    }
    if raw.starts_with(&[0x89, 0x50, 0x4E, 0x47]) {
        let fim = raw.len().min(512);
        if raw[..fim].windows(4).any(|w| w == b"acTL") {
            return Some("image/png");
        }
    }
    None
}

fn detectar_mime(raw: &[u8]) -> &'static str {
    if raw.starts_with(&[0x89, 0x50, 0x4E, 0x47]) {
        "image/png"
    } else if raw.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "image/jpeg"
    } else if raw.starts_with(b"GIF8") {
        "image/gif"
    } else if raw.len() >= 12 && &raw[0..4] == b"RIFF" && &raw[8..12] == b"WEBP" {
        "image/webp"
    } else {
        "application/octet-stream"
    }
}

fn config_tipo(tipo: &str) -> Option<(u32, u32, u8)> {
    match tipo {
        "capa" => Some((260, 390, 86)),
        "hero" => Some((960, 540, 86)),
        "bg" => Some((256, 144, 78)),
        "header" => Some((220, 124, 82)),
        "logo" => Some((640, 320, 90)),
        _ => None,
    }
}

pub fn servir_otimizado(path: &Path, tipo: &str) -> Option<(Vec<u8>, &'static str)> {
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    let len = meta.len();
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());

    let Some((max_w, max_h, jpeg_q)) = config_tipo(tipo) else {
        let raw = fs::read(path).ok()?;
        let mime = detectar_mime(&raw);
        return Some((raw, mime));
    };

    let key = fnv1a_64(path.to_string_lossy().as_bytes());
    let dir = cache_dir();
    let cache_jpg = dir.join(format!("{key:016x}_{tipo}_{len}_{mtime}.jpg"));
    let cache_png = dir.join(format!("{key:016x}_{tipo}_{len}_{mtime}.png"));

    if tipo == "logo" {
        if let Ok(b) = fs::read(&cache_png) {
            return Some((b, "image/png"));
        }
    } else if let Ok(b) = fs::read(&cache_jpg) {
        return Some((b, "image/jpeg"));
    } else if tipo == "capa" {
        if let Ok(b) = fs::read(&cache_png) {
            return Some((b, "image/png"));
        }
    }

    let raw = fs::read(path).ok()?;
    if let Some(mime_anim) = eh_animada(&raw) {
        return Some((raw, mime_anim));
    }
    let orig_mime = detectar_mime(&raw);

    let Ok(img) = image::load_from_memory(&raw) else {
        return Some((raw, orig_mime));
    };

    if img.width() <= max_w && img.height() <= max_h && tipo != "bg" && raw.len() <= 180_000 {
        return Some((raw, orig_mime));
    }

    let resized = if img.width() > max_w || img.height() > max_h {
        img.resize(max_w, max_h, FilterType::Triangle)
    } else {
        img
    };

    let usar_png = tipo == "logo" || (tipo == "capa" && resized.color().has_alpha());
    let mut out = Vec::with_capacity(32 * 1024);
    let (mime, cache_arq) = if usar_png {
        let mut cursor = Cursor::new(&mut out);
        if resized.write_to(&mut cursor, ImageFormat::Png).is_err() {
            return Some((raw, orig_mime));
        }
        ("image/png", cache_png)
    } else {
        let rgb = resized.to_rgb8();
        let mut enc = JpegEncoder::new_with_quality(&mut out, jpeg_q);
        if enc
            .encode(rgb.as_raw(), rgb.width(), rgb.height(), image::ExtendedColorType::Rgb8)
            .is_err()
        {
            return Some((raw, orig_mime));
        }
        ("image/jpeg", cache_jpg)
    };

    let _ = fs::create_dir_all(&dir);
    let _ = fs::write(&cache_arq, &out);
    Some((out, mime))
}

pub fn limpar_cache_excedente() {
    let dir = cache_dir();
    let Ok(entries) = fs::read_dir(&dir) else {
        return;
    };
    let mut files: Vec<(u64, PathBuf)> = entries
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if !p.is_file() {
                return None;
            }
            let m = e
                .metadata()
                .ok()
                .and_then(|md| md.modified().ok())
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs());
            Some((m, p))
        })
        .collect();
    if files.len() <= CACHE_MAX_ARQUIVOS {
        return;
    }
    files.sort_by_key(|(m, _)| *m);
    let remover = files.len().saturating_sub(CACHE_ALVO_ARQUIVOS);
    for (_, p) in files.into_iter().take(remover) {
        let _ = fs::remove_file(p);
    }
}
