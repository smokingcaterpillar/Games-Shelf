use crate::{abrir_uri, api, credenciais, disco, listar_jogos, Jogo};
use serde_json::{json, Value};
use std::{fs, path::{Path, PathBuf}, process::Command, time::{Duration, SystemTime, UNIX_EPOCH}};
use winreg::{enums::HKEY_CURRENT_USER, RegKey};

fn novo(launcher: &'static str, id: &str, nome: String, p: &Path, alvo: String) -> Jogo {
    Jogo { chave: format!("{}:{id}", launcher.to_lowercase()), nome, launcher, appid: None, minutos: None, instalado: true, bytes: None, disco: disco(p), ultimo: 0, pasta: p.to_string_lossy().into(), alvo, ..Default::default() }
}
fn ler(p: &Path) -> Option<Value> { serde_json::from_str(&fs::read_to_string(p).ok()?).ok() }
fn itens(p: &Path) -> impl Iterator<Item = PathBuf> { fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()) }

// Acha jogos da Epic (.egstore) e da GOG (goggame-*.info) direto nas pastas
pub fn varrer(ja: &[Jogo]) -> Vec<Jogo> {
    let norm = |s: &str| s.replace('/', "\\").to_lowercase();
    let mut v = vec![];
    for d in sysinfo::Disks::new_with_refreshed_list().iter() {
        for base in ["Epic Games", "Program Files/Epic Games", "GOG Games", "Program Files (x86)/GOG Galaxy/Games", "Games", "Jogos", ""] {
            for p in itens(&d.mount_point().join(base)) {
                if ja.iter().any(|j| norm(&j.pasta) == norm(&p.to_string_lossy())) { continue; }
                let nome = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
                if let Some(app) = itens(&p.join(".egstore")).filter(|f| f.extension().is_some_and(|e| e == "mancpn")).find_map(|f| ler(&f)?["AppName"].as_str().map(String::from)) {
                    v.push(novo("Epic", &app, nome, &p, format!("com.epicgames.launcher://apps/{app}?action=launch&silent=true")));
                } else if let Some(i) = itens(&p).filter(|f| { let n = f.file_name().unwrap_or_default().to_string_lossy().into_owned(); n.starts_with("goggame-") && n.ends_with(".info") }).find_map(|f| ler(&f)) {
                    let exe = i["playTasks"].as_array().and_then(|t| t.iter().find(|x| x["isPrimary"] == true)).and_then(|x| x["path"].as_str());
                    if let Some(exe) = exe {
                        v.push(novo("GOG", i["gameId"].as_str().unwrap_or(&nome), i["name"].as_str().unwrap_or(&nome).into(), &p, p.join(exe).to_string_lossy().into()));
                    }
                }
            }
        }
    }
    v
}

fn arquivo() -> PathBuf { PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("biblioteca-jogos-sessoes.json") }

#[tauri::command]
pub fn sessoes() -> Value { ler(&arquivo()).unwrap_or(json!({})) }

// Conta 1 minuto por jogo (fora da Steam) que esteja aberto
pub fn vigiar() {
    std::thread::spawn(|| {
        let mut sys = sysinfo::System::new();
        let mut jogos = vec![];
        for n in 0u64.. {
            if n % 10 == 0 {
                jogos = listar_jogos().into_iter().filter(|j| j.launcher != "Steam" && !j.pasta.is_empty()).collect();
                jogos.extend(crate::recomp::varrer_jogos_recomp());
            }
            std::thread::sleep(Duration::from_secs(60));
            sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
            let mut t = sessoes();
            let agora = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
            for j in &jogos {
                let pasta = j.pasta.replace('/', "\\").to_lowercase();
                if sys.processes().values().any(|p| p.exe().is_some_and(|e| e.to_string_lossy().replace('/', "\\").to_lowercase().starts_with(&pasta))) {
                    t[&j.chave] = json!({ "m": t[&j.chave]["m"].as_u64().unwrap_or(0) + 1, "u": agora });
                }
            }
            let _ = fs::write(arquivo(), t.to_string());
        }
    });
}

#[tauri::command(async)]
pub fn detalhe(id: u32) -> Value {
    api(format!("https://store.steampowered.com/api/appdetails?appids={id}&l=brazilian")).map_or(Value::Null, |j| j[id.to_string()]["data"].clone())
}

#[tauri::command(async)]
pub fn promocoes() -> Vec<Value> {
    let mut v = vec![];
    let item = |id: u64, nome: &Value, p: &Value, desejado: bool| json!({ "id": id, "nome": nome, "desconto": p["discount_percent"], "preco": p["final_price"].as_u64().or(p["final"].as_u64()), "desejado": desejado });
    if let Ok(c) = credenciais(&"0".repeat(32)) {
        let sid = c.split("steamid=").nth(1).unwrap_or("");
        let w = api(format!("https://api.steampowered.com/IWishlistService/GetWishlist/v1/?steamid={sid}")).unwrap_or_default();
        let ids: Vec<String> = w["response"]["items"].as_array().into_iter().flatten().filter_map(|i| i["appid"].as_u64()).map(|i| i.to_string()).collect();
        for lote in ids.chunks(100) {
            let r = api(format!("https://store.steampowered.com/api/appdetails?appids={}&filters=price_overview&cc=br", lote.join(","))).unwrap_or_default();
            for id in lote {
                let p = &r[id]["data"]["price_overview"];
                if p["discount_percent"].as_u64().unwrap_or(0) > 0 && v.len() < 30 {
                    let d = detalhe(id.parse().unwrap_or(0));
                    v.push(item(id.parse().unwrap_or(0), &d["name"], p, true));
                }
            }
        }
    }
    let f = api("https://store.steampowered.com/api/featuredcategories?cc=br&l=brazilian".into()).unwrap_or_default();
    for i in f["specials"]["items"].as_array().into_iter().flatten() { v.push(item(i["id"].as_u64().unwrap_or(0), &i["name"], i, false)); }
    v
}

// Tamanho da pasta de um jogo manual (sobe pastas como bin/Win64 até a raiz do jogo)
#[tauri::command(async)]
pub fn medir_jogo(caminho: String) -> Result<Value, String> {
    let exe = Path::new(caminho.trim().trim_matches('"'));
    if !exe.is_file() { return Err("Arquivo .exe não encontrado".into()); }
    let mut raiz = exe.parent().ok_or("pasta inválida")?.to_path_buf();
    let generica = |p: &Path| p.file_name().map(|n| n.to_string_lossy().to_lowercase())
        .is_some_and(|n| matches!(n.as_str(), "bin" | "bin64" | "bin32" | "binaries" | "win64" | "win32" | "x64" | "x86" | "shipping" | "retail"));
    while generica(&raiz) { match raiz.parent() { Some(p) if p.parent().is_some() => raiz = p.to_path_buf(), _ => break } }
    fn soma(p: &Path) -> u64 {
        fs::read_dir(p).into_iter().flatten().flatten().map(|e| match e.file_type() {
            Ok(t) if t.is_dir() => soma(&e.path()),
            Ok(t) if t.is_file() => e.metadata().map_or(0, |m| m.len()),
            _ => 0,
        }).sum()
    }
    // Nunca soma um disco inteiro
    let bytes = if raiz.parent().is_none() { fs::metadata(exe).map_or(0, |m| m.len()) } else { soma(&raiz) };
    Ok(json!({ "bytes": bytes, "pasta": raiz.to_string_lossy() }))
}

#[tauri::command]
pub fn abrir_pasta(pasta: String) -> Result<(), String> {
    if !Path::new(&pasta).is_dir() { return Err("Pasta não encontrada".into()); }
    Command::new("explorer").arg(pasta.replace('/', "\\")).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn tela_cheia(window: tauri::Window) { let _ = window.set_fullscreen(!window.is_fullscreen().unwrap_or(false)); }

#[tauri::command]
pub fn iniciar_com_windows(ligar: bool) -> Result<(), String> {
    let (k, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Run").map_err(|e| e.to_string())?;
    if ligar {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        k.set_value("BibliotecaJogos", &format!("\"{}\" --bandeja", exe.display())).map_err(|e| e.to_string())
    } else { let _ = k.delete_value("BibliotecaJogos"); let _ = abrir_uri; Ok(()) }
}

// ---------- Avaliações Steam (#24) — novo endpoint oficial WebAPI ----------
#[tauri::command(async)]
pub fn avaliacoes(id: u32) -> Value {
    let url = format!("https://api.steampowered.com/IUserReviewsService/GetAppReviews/v1/?appid={id}&language=all&num_per_page=0");
    api(url).map(|j| j["response"]["query_summary"].clone()).unwrap_or(Value::Null)
}

// ---------- Tempo para zerar (#4) — via API oficial IGDB (game_time_to_beats) ----------
#[tauri::command(async)]
pub fn hltb(nome: String) -> Value {
    let n = nome.trim();
    if n.is_empty() { return Value::Null; }
    let Some((cid, sec)) = igdb_creds() else { return Value::Null };
    let Ok(tok_resp) = ureq::post("https://id.twitch.tv/oauth2/token")
        .timeout(Duration::from_secs(12))
        .send_form(&[("client_id", &cid), ("client_secret", &sec), ("grant_type", "client_credentials")])
        else { return Value::Null };
    let Ok(tok_res) = tok_resp.into_json::<Value>() else { return Value::Null };
    let Some(tk) = tok_res["access_token"].as_str() else { return Value::Null };
    let safe = n.replace('"', "");
    let Ok(g_resp) = ureq::post("https://api.igdb.com/v4/games")
        .set("Client-ID", &cid)
        .set("Authorization", &format!("Bearer {tk}"))
        .timeout(Duration::from_secs(12))
        .send_string(&format!("fields id,name; search \"{safe}\"; limit 1;"))
        else { return Value::Null };
    let Ok(games) = g_resp.into_json::<Value>() else { return Value::Null };
    let Some(gid) = games.as_array().and_then(|a| a.first()).and_then(|g| g["id"].as_u64()) else { return Value::Null };
    let Ok(t_resp) = ureq::post("https://api.igdb.com/v4/game_time_to_beats")
        .set("Client-ID", &cid)
        .set("Authorization", &format!("Bearer {tk}"))
        .timeout(Duration::from_secs(12))
        .send_string(&format!("fields hastily,normally,completely; where game_id = {gid}; limit 1;"))
        else { return Value::Null };
    let Ok(arr) = t_resp.into_json::<Value>() else { return Value::Null };
    let Some(t) = arr.as_array().and_then(|a| a.first()) else { return Value::Null };
    let hrs = |k: &str| { let s = t[k].as_f64().unwrap_or(0.0); if s > 0.0 { (s / 3600.0 * 10.0).round() / 10.0 } else { 0.0 } };
    let (main, extra, comp) = (hrs("hastily"), hrs("normally"), hrs("completely"));
    if main == 0.0 && extra == 0.0 && comp == 0.0 { return Value::Null; }
    json!({ "fonte": "IGDB", "main": main, "extra": extra, "completionist": comp })
}

// ---------- IGDB Modo de Jogo (#1) ----------
fn igdb_cofre() -> Result<keyring::Entry, String> {
    keyring::Entry::new("biblioteca-jogos", "igdb").map_err(|e| e.to_string())
}
fn igdb_creds() -> Option<(String, String)> {
    let v: Value = serde_json::from_str(&igdb_cofre().ok()?.get_password().ok()?).ok()?;
    let id = v["id"].as_str()?.trim().to_string();
    let sec = v["secret"].as_str()?.trim().to_string();
    (!id.is_empty() && !sec.is_empty()).then_some((id, sec))
}
fn modos_arq() -> PathBuf {
    PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("biblioteca-jogos-modos.json")
}
#[tauri::command]
pub fn igdb_status() -> bool { igdb_creds().is_some() }

#[tauri::command]
pub fn igdb_salvar(client_id: String, client_secret: String) -> Result<(), String> {
    let (id, sec) = (client_id.trim(), client_secret.trim());
    if id.is_empty() || sec.is_empty() {
        return match igdb_cofre()?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(e.to_string()),
        };
    }
    igdb_cofre()?.set_password(&json!({ "id": id, "secret": sec }).to_string()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn igdb_cache() -> Value {
    ler(&modos_arq()).unwrap_or_else(|| json!({}))
}

#[tauri::command(async)]
pub fn igdb_modos(nomes: Vec<String>) -> Result<Value, String> {
    let (cid, sec) = igdb_creds().ok_or("Configure Client ID e Client Secret da Twitch/IGDB em ⚙ > Conta")?;
    let tok_res: Value = ureq::post("https://id.twitch.tv/oauth2/token")
        .timeout(Duration::from_secs(15))
        .send_form(&[("client_id", &cid), ("client_secret", &sec), ("grant_type", "client_credentials")])
        .map_err(|e| format!("Falha ao autenticar na Twitch: {e}"))?
        .into_json().map_err(|e| e.to_string())?;
    let tk = tok_res["access_token"].as_str().ok_or("Twitch não devolveu token")?;
    let mut cache = ler(&modos_arq()).and_then(|v| v.as_object().cloned()).unwrap_or_default();
    let faltam: Vec<String> = nomes.into_iter().filter(|n| !n.trim().is_empty() && !cache.contains_key(&n.to_lowercase())).take(120).collect();
    for chunk in faltam.chunks(10) {
        for nome in chunk {
            let safe = nome.replace('"', "");
            let query = format!("fields name,game_modes.name; search \"{safe}\"; limit 1;");
            let Ok(r) = ureq::post("https://api.igdb.com/v4/games")
                .set("Client-ID", &cid)
                .set("Authorization", &format!("Bearer {tk}"))
                .timeout(Duration::from_secs(12))
                .send_string(&query) else { continue };
            let Ok(arr) = r.into_json::<Value>() else { continue };
            let modos: Vec<String> = arr.as_array().and_then(|a| a.first())
                .and_then(|g| g["game_modes"].as_array())
                .into_iter().flatten()
                .filter_map(|m| m["name"].as_str().map(String::from))
                .collect();
            cache.insert(nome.to_lowercase(), json!(modos));
        }
    }
    let val = Value::Object(cache);
    let _ = fs::write(modos_arq(), val.to_string());
    Ok(val)
}
