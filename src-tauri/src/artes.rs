// Troca de artes (capa, hero e logo) via SteamGridDB, URL ou arquivo local
use serde_json::{json, Map, Value};
use std::{fs, path::{Path, PathBuf}, time::{Duration, SystemTime, UNIX_EPOCH}};

fn agora_ms() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis())
}

fn detectar_ext_bytes(buf: &[u8]) -> Option<&'static str> {
    if buf.starts_with(&[0x89, 0x50, 0x4E, 0x47]) {
        Some("png")
    } else if buf.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if buf.starts_with(b"GIF8") {
        Some("gif")
    } else if buf.len() >= 12 && &buf[0..4] == b"RIFF" && &buf[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

fn origem_url(u: &str) -> Option<String> {
    let (scheme, rest) = u.split_once("://")?;
    let host = rest.split('/').next()?;
    if host.is_empty() { return None; }
    Some(format!("{scheme}://{host}/"))
}

fn baixar_imagem(url: &str) -> Option<(Vec<u8>, &'static str)> {
    let mut req = ureq::get(url)
        .set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
        .set("Accept", "image/avif,image/webp,image/apng,image/*,*/*;q=0.8")
        .timeout(Duration::from_secs(15));
    if let Some(referer) = origem_url(url) {
        req = req.set("Referer", &referer);
    }
    let resp = req.call().ok()?;
    let mut buf = Vec::new();
    let mut reader = std::io::Read::take(resp.into_reader(), 25 * 1024 * 1024);
    std::io::Read::read_to_end(&mut reader, &mut buf).ok()?;
    if buf.len() <= 64 {
        return None;
    }
    let ext = detectar_ext_bytes(&buf)?;
    Some((buf, ext))
}

const SGDB_API: &str = "https://www.steamgriddb.com/api/v2";

fn cofre() -> Result<keyring::Entry, String> {
    keyring::Entry::new("biblioteca-jogos", "steamgriddb").map_err(|e| e.to_string())
}

fn chave_sgdb() -> Option<String> {
    cofre().ok()?.get_password().ok().filter(|s| !s.trim().is_empty())
}

fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn erro(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(401, _) => "Chave da SteamGridDB inválida ou revogada".into(),
        ureq::Error::Status(404, _) => "Nada encontrado na SteamGridDB".into(),
        ureq::Error::Status(c, r) => format!("HTTP {c}: {}", r.into_string().unwrap_or_default().chars().take(120).collect::<String>()),
        e => e.to_string(),
    }
}

fn sgdb_get(path: &str) -> Result<Value, String> {
    let key = chave_sgdb().ok_or("Configure sua chave da SteamGridDB em ⚙ > Conta")?;
    ureq::get(&format!("{SGDB_API}{path}"))
        .set("Authorization", &format!("Bearer {key}"))
        .timeout(Duration::from_secs(15))
        .call()
        .map_err(erro)?
        .into_json()
        .map_err(|e| e.to_string())
}

fn appdata() -> PathBuf {
    PathBuf::from(std::env::var("APPDATA").unwrap_or_default())
}

fn artes_arq() -> PathBuf {
    appdata().join("biblioteca-jogos-artes.json")
}

fn pasta_custom() -> PathBuf {
    appdata().join("biblioteca-jogos-artes")
}

fn ler_mapa() -> Map<String, Value> {
    fs::read_to_string(artes_arq())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn gravar_mapa(m: &Map<String, Value>) -> Result<(), String> {
    fs::write(artes_arq(), Value::Object(m.clone()).to_string()).map_err(|e| e.to_string())
}

fn slug(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect()
}

// Serve arquivos locais copiados para %APPDATA%\biblioteca-jogos-artes via protocolo capa://
pub fn caminho_custom(nome: &str) -> Option<PathBuf> {
    if nome.contains('/') || nome.contains('\\') || nome.contains("..") {
        return None;
    }
    let p = pasta_custom().join(nome);
    p.is_file().then_some(p)
}

#[allow(dead_code)]
pub fn ler_custom(nome: &str) -> Option<Vec<u8>> {
    fs::read(caminho_custom(nome)?).ok()
}

#[tauri::command]
pub fn sgdb_status() -> bool {
    chave_sgdb().is_some()
}

#[tauri::command]
pub fn sgdb_salvar(chave: String) -> Result<(), String> {
    let c = chave.trim();
    if c.is_empty() {
        return match cofre()?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(e.to_string()),
        };
    }
    cofre()?.set_password(c).map_err(|e| format!("Não consegui salvar a chave: {e}"))
}

#[tauri::command(async)]
pub fn sgdb_buscar_jogos(nome: String) -> Result<Vec<Value>, String> {
    let n = nome.trim();
    if n.is_empty() {
        return Ok(vec![]);
    }
    let j = sgdb_get(&format!("/search/autocomplete/{}", encode(n)))?;
    Ok(j["data"]
        .as_array()
        .into_iter()
        .flatten()
        .take(10)
        .map(|g| json!({ "id": g["id"], "name": g["name"], "release_date": g["release_date"] }))
        .collect())
}

#[tauri::command(async)]
pub fn sgdb_buscar_artes(sgdb_id: u64, tipo: String) -> Result<Vec<Value>, String> {
    let path = match tipo.as_str() {
        "capa" => format!("/grids/game/{sgdb_id}?dimensions=600x900&types=static,animated&limit=24"),
        "hero" => format!("/heroes/game/{sgdb_id}?limit=24"),
        "logo" => format!("/logos/game/{sgdb_id}?limit=24"),
        _ => return Err("Tipo de arte inválido".into()),
    };
    let j = sgdb_get(&path)?;
    Ok(j["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|i| {
            Some(json!({
                "url": i["url"].as_str()?,
                "thumb": i["thumb"].as_str().unwrap_or(i["url"].as_str()?),
                "width": i["width"],
                "height": i["height"],
                "anim": i["mime"].as_str().is_some_and(|m| m.contains("gif") || m.contains("webp") || m.contains("apng"))
                    || i["url"].as_str().is_some_and(|u| { let l = u.to_lowercase(); l.contains(".gif") || l.contains(".apng") })
            }))
        })
        .collect())
}

#[tauri::command]
pub fn artes_personalizadas() -> Value {
    Value::Object(ler_mapa())
}

#[tauri::command(async)]
pub fn arte_definir(chave: String, tipo: String, url: String, thumb: Option<String>) -> Result<String, String> {
    if !matches!(tipo.as_str(), "capa" | "hero" | "logo") {
        return Err("Tipo de arte inválido".into());
    }
    let limpo = url.trim().trim_matches('"').to_string();
    let mut m = ler_mapa();

    if limpo.is_empty() {
        if let Some(obj) = m.get_mut(&chave).and_then(|v| v.as_object_mut()) {
            obj.remove(&tipo);
            if obj.is_empty() {
                m.remove(&chave);
            }
        }
        gravar_mapa(&m)?;
        return Ok(String::new());
    }

    if limpo == "none" {
        let entry = m.entry(chave).or_insert_with(|| json!({}));
        if let Some(obj) = entry.as_object_mut() {
            obj.insert(tipo, Value::String("none".into()));
        }
        gravar_mapa(&m)?;
        return Ok("none".into());
    }

    let final_url = if limpo.starts_with("http://") || limpo.starts_with("https://") {
        let mut baixado = baixar_imagem(&limpo);
        if baixado.is_none() {
            if let Some(t) = thumb.as_deref().map(str::trim).filter(|t| {
                !t.is_empty() && *t != limpo && (t.starts_with("http://") || t.starts_with("https://"))
            }) {
                baixado = baixar_imagem(t);
            }
        }
        let Some((buf, ext)) = baixado else {
            return Err("Não foi possível baixar essa imagem (o site bloqueou o acesso). Tente outra opção ou copie e cole com Ctrl+V.".into());
        };
        let dir = pasta_custom();
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let nome = format!("{}_{}.{}", slug(&chave), tipo, ext);
        fs::write(dir.join(&nome), &buf).map_err(|e| e.to_string())?;
        format!("http://capa.localhost/custom/{nome}?v={}", agora_ms())
    } else {
        let p = Path::new(&limpo);
        if !p.is_file() {
            return Err("Arquivo local não encontrado".into());
        }
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("png").to_lowercase();
        if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "gif") {
            return Err("Formato não suportado (use png, jpg, webp ou gif)".into());
        }
        let dir = pasta_custom();
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let nome = format!("{}_{}.{}", slug(&chave), tipo, ext);
        fs::copy(p, dir.join(&nome)).map_err(|e| e.to_string())?;
        format!("http://capa.localhost/custom/{nome}?v={}", agora_ms())
    };

    let entry = m.entry(chave).or_insert_with(|| json!({}));
    if let Some(obj) = entry.as_object_mut() {
        obj.insert(tipo, Value::String(final_url.clone()));
    }
    gravar_mapa(&m)?;
    Ok(final_url)
}

#[tauri::command]
pub fn arte_limpar(chave: String) -> Result<(), String> {
    let mut m = ler_mapa();
    m.remove(&chave);
    gravar_mapa(&m)
}

fn unescape_html(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

// Busca imagens na Web via Bing Images (sem precisar de chave de API)
#[tauri::command(async)]
pub fn web_buscar_artes(query: String, tipo: String) -> Result<Vec<Value>, String> {
    let q_trim = query.trim();
    if q_trim.is_empty() {
        return Ok(vec![]);
    }
    let q_low = q_trim.to_lowercase();
    let full_q = match tipo.as_str() {
        "hero" if !q_low.contains("wallpaper") && !q_low.contains("hero") => format!("{q_trim} wallpaper 1920x1080"),
        "logo" if !q_low.contains("logo") => format!("{q_trim} logo transparent png"),
        "capa" if !q_low.contains("cover") && !q_low.contains("boxart") && !q_low.contains("capa") => format!("{q_trim} cover art"),
        _ => q_trim.to_string(),
    };
    let url = format!("https://www.bing.com/images/async?q={}&first=1&count=28&adlt=off", encode(&full_q));
    let html = ureq::get(&url)
        .set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
        .set("Accept-Language", "pt-BR,pt;q=0.9,en;q=0.8")
        .timeout(Duration::from_secs(15))
        .call()
        .map_err(|e| e.to_string())?
        .into_string()
        .map_err(|e| e.to_string())?;

    let mut out = vec![];
    let mut vistos = vec![];
    let mut rest = html.as_str();
    let marker = "murl&quot;:&quot;";
    let t_marker = "turl&quot;:&quot;";
    let end_q = "&quot;";
    while let Some(pos) = rest.find(marker) {
        let after = &rest[pos + marker.len()..];
        let Some(end) = after.find(end_q) else { break };
        let murl = unescape_html(&after[..end]);
        let thumb = after[end..]
            .find(t_marker)
            .and_then(|tp| {
                let ta = &after[end + tp + t_marker.len()..];
                ta.find(end_q).map(|te| unescape_html(&ta[..te]))
            })
            .unwrap_or_else(|| murl.clone());
        rest = &after[end + end_q.len()..];
        if (murl.starts_with("http://") || murl.starts_with("https://")) && !vistos.contains(&murl) {
            vistos.push(murl.clone());
            out.push(json!({ "url": murl, "thumb": thumb, "anim": false }));
            if out.len() >= 24 {
                break;
            }
        }
    }
    Ok(out)
}

fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let val = |b: u8| -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    };
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0u32;
    for b in input.bytes() {
        if b == b'=' {
            break;
        }
        if let Some(v) = val(b) {
            buf = (buf << 6) | (v as u32);
            bits += 6;
            if bits >= 8 {
                bits -= 8;
                out.push(((buf >> bits) & 0xff) as u8);
            }
        }
    }
    Ok(out)
}

// Salva imagem enviada via Ctrl+V ou seletor de arquivo (data:image/...;base64,...)
#[tauri::command]
pub fn arte_definir_bytes(chave: String, tipo: String, data_url: String) -> Result<String, String> {
    if !matches!(tipo.as_str(), "capa" | "hero" | "logo") {
        return Err("Tipo de arte inválido".into());
    }
    let (meta, b64) = data_url.split_once(',').ok_or("Imagem inválida")?;
    let ext = if meta.contains("image/png") {
        "png"
    } else if meta.contains("image/webp") {
        "webp"
    } else if meta.contains("image/gif") {
        "gif"
    } else if meta.contains("image/jpeg") || meta.contains("image/jpg") {
        "jpg"
    } else {
        return Err("Formato não suportado (use png, jpg, webp ou gif)".into());
    };
    let bytes = decode_base64(b64)?;
    if bytes.len() < 64 {
        return Err("Imagem vazia ou corrompida".into());
    }
    let dir = pasta_custom();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let nome = format!("{}_{}.{}", slug(&chave), tipo, ext);
    fs::write(dir.join(&nome), &bytes).map_err(|e| e.to_string())?;
    let final_url = format!("http://capa.localhost/custom/{nome}?v={}", agora_ms());
    let mut m = ler_mapa();
    let entry = m.entry(chave).or_insert_with(|| json!({}));
    if let Some(obj) = entry.as_object_mut() {
        obj.insert(tipo, Value::String(final_url.clone()));
    }
    gravar_mapa(&m)?;
    Ok(final_url)
}

// Busca capa/hero/logo automaticamente (SteamGridDB -> arquivos locais na pasta)
#[tauri::command(async)]
pub fn auto_arte(chave: String, nome: String, local_capa: Option<String>, local_hero: Option<String>) -> Value {
    let mapa = ler_mapa();
    if let Some(ex) = mapa.get(&chave).and_then(|v| v.as_object()) {
        if ex.get("capa").and_then(|v| v.as_str()).is_some_and(|s| !s.is_empty()) {
            return Value::Object(ex.clone());
        }
    }

    let mut out = json!({});
    let norm = |s: &str| -> String {
        s.chars().filter(|c| c.is_ascii_alphanumeric()).flat_map(|c| c.to_lowercase()).collect()
    };

    if chave_sgdb().is_some() && !nome.trim().is_empty() {
        if let Ok(j) = sgdb_get(&format!("/search/autocomplete/{}", encode(nome.trim()))) {
            let alvo = norm(&nome);
            let gid = j["data"].as_array().and_then(|arr| {
                arr.iter()
                    .find(|g| norm(g["name"].as_str().unwrap_or("")) == alvo)
                    .or_else(|| arr.first())
                    .and_then(|g| g["id"].as_u64())
            });
            if let Some(id) = gid {
                for (tipo, path) in [
                    ("capa", format!("/grids/game/{id}?dimensions=600x900&types=static&limit=4")),
                    ("hero", format!("/heroes/game/{id}?limit=4")),
                    ("logo", format!("/logos/game/{id}?limit=4")),
                ] {
                    if let Ok(res) = sgdb_get(&path) {
                        if let Some(url) = res["data"].as_array().and_then(|a| a.first()).and_then(|i| i["url"].as_str()) {
                            if let Ok(saved) = arte_definir(chave.clone(), tipo.into(), url.into(), None) {
                                if !saved.is_empty() {
                                    out[tipo] = Value::String(saved);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if out.get("capa").is_none() {
        if let Some(lc) = local_capa.filter(|s| !s.trim().is_empty()) {
            if let Ok(saved) = arte_definir(chave.clone(), "capa".into(), lc, None) {
                if !saved.is_empty() {
                    out["capa"] = Value::String(saved);
                }
            }
        }
    }
    if out.get("hero").is_none() {
        if let Some(lh) = local_hero.filter(|s| !s.trim().is_empty()) {
            if let Ok(saved) = arte_definir(chave, "hero".into(), lh, None) {
                if !saved.is_empty() {
                    out["hero"] = Value::String(saved);
                }
            }
        }
    }

    out
}
