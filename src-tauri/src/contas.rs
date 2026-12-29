// Login nas contas da Epic e da GOG (OAuth) e lista de todos os jogos comprados
use crate::{api, Jogo};
use serde_json::{json, Map, Value};
use std::{collections::{HashMap, HashSet}, fs, path::{Path, PathBuf}, sync::{mpsc, Mutex}, time::Duration};
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder};
use winreg::{enums::HKEY_CURRENT_USER, RegKey};

// Mesmos clientes públicos usados pelo Legendary/Heroic (Epic) e pelo GOG Galaxy
const EPIC_BASIC: &str = "Basic MzRhMDJjZjhmNDQxNGUyOWIxNTkyMTg3NmRhMzZmOWE6ZGFhZmJjY2M3Mzc3NDUwMzlkZmZlNTNkOTRmYzc2Y2Y=";
const EPIC_OAUTH: &str = "https://account-public-service-prod03.ol.epicgames.com/account/api/oauth/token";
const EPIC_LIB: &str = "https://library-service.live.use1a.on.epicgames.com/library/api/public";
pub const EPIC_LOGIN: &str = "https://www.epicgames.com/id/login?redirectUrl=https%3A%2F%2Fwww.epicgames.com%2Fid%2Fapi%2Fredirect%3FclientId%3D34a02cf8f4414e29b15921876da36f9a%26responseType%3Dcode";
const GOG_ID: &str = "46899977096215655";
const GOG_SECRET: &str = "9d85c43b1482497dbbce61f6e4aa173a433796eeae2ca8c5f6129f2dc4de46d9";
const GOG_REDIRECT: &str = "https://embed.gog.com/on_login_success?origin=client";
const RETORNO: &str = "https://biblioteca.localhost/retorno";

// Na página final do login da Epic o código vem no corpo (JSON); o script o devolve pela URL
const SCRIPT_EPIC: &str = r#"(function(){if(!location.href.includes("/id/api/redirect"))return;const t=setInterval(()=>{try{const j=JSON.parse(document.body.innerText);clearInterval(t);if(j.authorizationCode)location.href="https://biblioteca.localhost/retorno?code="+encodeURIComponent(j.authorizationCode)}catch(e){}},300)})();"#;

// ---------- Cofre de Credenciais do Windows ----------
fn cofre(loja: &str) -> Result<keyring::Entry, String> { keyring::Entry::new("biblioteca-jogos", loja).map_err(|e| e.to_string()) }
fn guardar(loja: &str, v: &Value) -> Result<(), String> { cofre(loja)?.set_password(&v.to_string()).map_err(|e| format!("Não consegui salvar o login: {e}")) }
fn lido(loja: &str) -> Option<Value> { serde_json::from_str(&cofre(loja).ok()?.get_password().ok()?).ok() }

// ---------- HTTP ----------
fn erro(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(c, r) => format!("HTTP {c}: {}", r.into_string().unwrap_or_default().chars().take(160).collect::<String>()),
        e => e.to_string(),
    }
}
fn get(url: &str, token: &str, q: &[(&str, &str)]) -> Result<Value, String> {
    let mut r = ureq::get(url).set("Authorization", &format!("Bearer {token}")).timeout(Duration::from_secs(20));
    for (k, v) in q { if !v.is_empty() { r = r.query(k, v); } }
    r.call().map_err(erro)?.into_json().map_err(|e| e.to_string())
}

// Roda f em até 8 threads ao mesmo tempo
fn paralelo<T: Sync, R: Send>(itens: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let f = &f;
    let tam = itens.len().div_ceil(8).max(1);
    std::thread::scope(|s| {
        let h: Vec<_> = itens.chunks(tam).map(|c| s.spawn(move || c.iter().map(f).collect::<Vec<R>>())).collect();
        h.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
    })
}

// ---------- Cache de capas e detalhes (evita baixar tudo a cada abertura) ----------
static TRAVA: Mutex<()> = Mutex::new(());
fn meta_arq() -> PathBuf { PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("biblioteca-jogos-meta.json") }
fn meta() -> Map<String, Value> { fs::read_to_string(meta_arq()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
fn gravar_meta(novos: Vec<(String, Value)>) -> Map<String, Value> {
    let _t = TRAVA.lock();
    let mut m = meta();
    if !novos.is_empty() { m.extend(novos); let _ = fs::write(meta_arq(), Value::Object(m.clone()).to_string()); }
    m
}
fn texto(m: &Value, k: &str) -> Option<String> { m[k].as_str().filter(|s| !s.is_empty()).map(String::from) }
fn lista(m: &Value, k: &str) -> Option<Vec<String>> {
    let v: Vec<String> = m[k].as_array()?.iter().filter_map(|x| x.as_str().map(String::from)).collect();
    (!v.is_empty()).then_some(v)
}

// ---------- Janela de login ----------
async fn janela(app: AppHandle, rotulo: &str, titulo: &str, url: &str, script: &str, pegar: fn(&Url) -> Option<String>) -> Result<String, String> {
    if let Some(w) = app.get_webview_window(rotulo) { let _ = w.set_focus(); return Err("A janela de login já está aberta".into()); }
    let (tx, rx) = mpsc::channel::<Option<String>>();
    let fim = tx.clone();
    let w = WebviewWindowBuilder::new(&app, rotulo, WebviewUrl::External(url.parse().map_err(|_| "endereço de login inválido")?))
        .title(titulo).inner_size(520.0, 780.0).center()
        .initialization_script(script)
        .on_navigation(move |u| match pegar(u) { Some(c) => { let _ = tx.send(Some(c)); false } None => true })
        .build().map_err(|e| e.to_string())?;
    w.on_window_event(move |e| if let tauri::WindowEvent::Destroyed = e { let _ = fim.send(None); });
    let r = tauri::async_runtime::spawn_blocking(move || rx.recv().ok().flatten()).await.map_err(|e| e.to_string())?;
    let _ = w.close();
    r.ok_or_else(|| "Login cancelado".into())
}
fn codigo_da_url(u: &Url, inicio: &str) -> Option<String> {
    u.as_str().starts_with(inicio).then(|| u.query_pairs().find(|(k, _)| k == "code").map(|(_, v)| v.into_owned())).flatten()
}

#[tauri::command]
pub async fn entrar(app: AppHandle, loja: String) -> Result<(), String> {
    match loja.as_str() {
        "epic" => {
            let c = janela(app, "login_epic", "Entrar na Epic Games", EPIC_LOGIN, SCRIPT_EPIC, |u| codigo_da_url(u, RETORNO)).await?;
            tauri::async_runtime::spawn_blocking(move || epic_codigo(c)).await.map_err(|e| e.to_string())?
        }
        "gog" => {
            let url = format!("https://auth.gog.com/auth?client_id={GOG_ID}&redirect_uri=https%3A%2F%2Fembed.gog.com%2Fon_login_success%3Forigin%3Dclient&response_type=code&layout=client2");
            let c = janela(app, "login_gog", "Entrar na GOG", &url, "", |u| codigo_da_url(u, "https://embed.gog.com/on_login_success")).await?;
            tauri::async_runtime::spawn_blocking(move || gog_token(&[("grant_type", "authorization_code"), ("code", &c), ("redirect_uri", GOG_REDIRECT)]).map(|_| ()))
                .await.map_err(|e| e.to_string())?
        }
        _ => Err("Loja desconhecida".into()),
    }
}

// Aceita o código puro ou o JSON inteiro copiado da página da Epic
#[tauri::command(async)]
pub fn epic_codigo(codigo: String) -> Result<(), String> {
    let t = codigo.trim();
    let c = serde_json::from_str::<Value>(t).ok().and_then(|j| j["authorizationCode"].as_str().map(String::from)).unwrap_or_else(|| t.trim_matches('"').to_string());
    if c.len() < 10 || c.contains(char::is_whitespace) { return Err("Código da Epic inválido".into()); }
    epic_token(&[("grant_type", "authorization_code"), ("code", &c)]).map(|_| ())
}

#[tauri::command]
pub fn contas() -> Value {
    json!({ "epic": lido("epic").map(|v| v["nome"].as_str().unwrap_or("conectada").to_string()), "gog": lido("gog").map(|_| "conectada") })
}

#[tauri::command]
pub fn sair(loja: String) -> Result<(), String> {
    if !matches!(loja.as_str(), "epic" | "gog") { return Err("Loja desconhecida".into()); }
    match cofre(&loja)?.delete_credential() { Ok(()) | Err(keyring::Error::NoEntry) => Ok(()), Err(e) => Err(e.to_string()) }
}

// ---------- Epic ----------
fn epic_token(pares: &[(&str, &str)]) -> Result<Value, String> {
    let mut f = vec![("token_type", "eg1")];
    f.extend_from_slice(pares);
    let j: Value = ureq::post(EPIC_OAUTH).set("Authorization", EPIC_BASIC).timeout(Duration::from_secs(20)).send_form(&f).map_err(erro)?.into_json().map_err(|e| e.to_string())?;
    let (Some(r), Some(_)) = (j["refresh_token"].as_str(), j["account_id"].as_str()) else { return Err("A Epic não devolveu o login".into()) };
    guardar("epic", &json!({ "refresh": r, "conta": j["account_id"], "nome": j["displayName"] }))?;
    Ok(j)
}

fn resumo_epic(it: &Value) -> Value {
    let imgs = it["keyImages"].as_array().cloned().unwrap_or_default();
    let img = |tipos: &[&str], tam: &str| tipos.iter().find_map(|t| imgs.iter().find(|k| k["type"] == *t)?["url"].as_str().map(String::from))
        .map(|u| if tam.is_empty() { u } else { format!("{u}{}{tam}", if u.contains('?') { '&' } else { '?' }) });
    let cats: Vec<&str> = it["categories"].as_array().into_iter().flatten().filter_map(|c| c["path"].as_str()).collect();
    let jogo = it["mainGameItem"].is_null() && !cats.iter().any(|c| matches!(*c, "addons" | "digitalextras" | "plugins" | "engines" | "addons/launchable"));
    let dev = it["developerDisplayName"].as_str().or(it["developer"].as_str()).filter(|d| !d.is_empty());
    let data = it["releaseInfo"].as_array().into_iter().flatten().filter_map(|r| r["dateAdded"].as_str()).min().map(|d| d.chars().take(10).collect::<String>());
    json!({
        "jogo": jogo, "nome": it["title"],
        "capa": img(&["DieselGameBoxTall", "OfferImageTall", "Thumbnail"], "h=480&w=360&resize=1"),
        "hero": img(&["DieselGameBox", "OfferImageWide", "DieselStoreFrontWide"], "w=1280&resize=1"),
        "logo": img(&["DieselGameBoxLogo"], ""),
        "dev": dev.map(|d| vec![d]), "data": data,
    })
}

// ---------- EGL v2 (com.epicgames.eglv2) ----------
fn ler_json(p: &Path) -> Option<Value> {
    serde_json::from_str(fs::read_to_string(p).ok()?.trim_start_matches('\u{feff}')).ok()
}

pub(crate) fn eglv2_dir() -> Option<PathBuf> {
    if let Ok(p) = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Software\\Epic Games\\EpicGamesLauncher")
        .and_then(|k| k.get_value::<String, _>("AppDataPath"))
        .map(PathBuf::from)
    {
        if p.join("installations.jsonl").is_file() || p.join("cache").is_dir() {
            return Some(p);
        }
    }
    let p = PathBuf::from(std::env::var("LOCALAPPDATA").ok()?).join("com.epicgames.eglv2");
    p.is_dir().then_some(p)
}

fn eglv2_catalogo(eg: &Path) -> Map<String, Value> {
    let mut out = Map::new();
    let Some(j) = ler_json(&eg.join("cache/prod/catalog-cache.json")) else { return out };
    if let Some(items) = j["items"].as_object() {
        for (id, entry) in items {
            if entry["item"].is_object() {
                out.insert(id.clone(), resumo_epic(&entry["item"]));
            }
        }
    }
    out
}

fn eglv2_horas(eg: &Path) -> HashMap<String, u64> {
    let mut m = HashMap::new();
    let Ok(accs) = fs::read_dir(eg.join("cache/prod/account")) else { return m };
    for acc in accs.flatten() {
        let Some(j) = ler_json(&acc.path().join("playtime-cache.json")) else { continue };
        for p in j["items"].as_array().into_iter().flatten() {
            if let (Some(app), Some(t)) = (p["artifactId"].as_str(), p["totalTime"].as_u64()) {
                m.entry(app.to_string()).and_modify(|v: &mut u64| *v = (*v).max(t)).or_insert(t);
            }
        }
    }
    m
}

fn eglv2_tamanhos(eg: &Path) -> HashMap<String, u64> {
    let mut m = HashMap::new();
    let Some(j) = ler_json(&eg.join("cache/disk-size-cache.json")) else { return m };
    for e in j["entries"].as_array().into_iter().flatten() {
        let Some(bytes) = e["bytes"].as_u64().or_else(|| e["bytes"].as_f64().map(|b| b as u64)) else { continue };
        if let Some(id) = e["app_id"]["itemId"].as_str().filter(|s| !s.is_empty()) {
            m.insert(id.to_string(), bytes);
        }
        if let Some(app) = e["app_id"]["appName"].as_str().filter(|s| !s.is_empty()) {
            m.insert(app.to_string(), bytes);
        }
    }
    m
}

fn eglv2_recs(eg: &Path) -> Vec<Value> {
    let mut recs = vec![];
    let mut vistos = HashSet::new();
    let Ok(accs) = fs::read_dir(eg.join("cache/prod/account")) else { return recs };
    for acc in accs.flatten() {
        let Some(j) = ler_json(&acc.path().join("library-cache.json")) else { continue };
        for it in j["items"].as_array().into_iter().flatten() {
            let (Some(ns), Some(id)) = (it["appId"]["namespaceId"].as_str(), it["appId"]["itemId"].as_str()) else { continue };
            if ns == "ue" || !vistos.insert(id.to_string()) { continue; }
            let app = it["appId"]["appName"].as_str().filter(|a| !a.is_empty()).unwrap_or(id);
            recs.push(json!({ "namespace": ns, "catalogItemId": id, "appName": app }));
        }
    }
    recs
}

pub(crate) fn epic_eglv2() -> Vec<Jogo> {
    let Some(eg) = eglv2_dir() else { return vec![] };
    let Ok(txt) = fs::read_to_string(eg.join("installations.jsonl")) else { return vec![] };
    let mut inst: HashMap<String, Value> = HashMap::new();
    for line in txt.lines() {
        let line = line.trim_start_matches('\u{feff}').trim();
        if line.is_empty() { continue; }
        let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
        let Some(id) = v["installationId"].as_str() else { continue };
        if v["deleted"] == true {
            inst.remove(id);
        } else {
            inst.insert(id.to_string(), v);
        }
    }

    let cat = eglv2_catalogo(&eg);
    let horas = eglv2_horas(&eg);
    let tams = eglv2_tamanhos(&eg);
    let cache_atual = meta();
    let seed: Vec<(String, Value)> = cat.iter()
        .filter(|(id, _)| !cache_atual.contains_key(&format!("epic:{id}")))
        .map(|(id, v)| (format!("epic:{id}"), v.clone()))
        .collect();
    let cache = gravar_meta(seed);

    inst.values().filter_map(|e| {
        let ns = e["namespace"].as_str().unwrap_or("");
        if ns.is_empty() || ns == "ue" { return None; }
        let dir = e["dir"].as_str().unwrap_or("").trim();
        let p = Path::new(dir);
        if dir.is_empty() || !p.is_dir() { return None; }
        let exe = e["launchExecutable"].as_str().unwrap_or("").trim();
        if !(e["complete"] == true || e["version"].is_string() || (!exe.is_empty() && p.join(exe).is_file())) {
            return None;
        }
        let id = e["itemId"].as_str().unwrap_or("").trim();
        let app = e["artifactId"].as_str().map(str::trim).filter(|a| !a.is_empty()).unwrap_or(id);
        if app.is_empty() { return None; }
        let m = (!id.is_empty()).then(|| cat.get(id).or_else(|| cache.get(&format!("epic:{id}")))).flatten();
        if m.is_some_and(|m| m["jogo"] == false) { return None; }
        let nome = m.and_then(|m| texto(m, "nome"))
            .or_else(|| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_else(|| app.to_string());
        let bytes = (!id.is_empty()).then(|| tams.get(id)).flatten().or_else(|| tams.get(app)).copied();
        let alvo = if !id.is_empty() {
            format!("com.epicgames.launcher://apps/{ns}%3A{id}%3A{app}?action=launch&silent=true")
        } else {
            format!("com.epicgames.launcher://apps/{app}?action=launch&silent=true")
        };
        Some(Jogo {
            chave: format!("epic:{app}"),
            nome,
            launcher: "Epic",
            instalado: true,
            bytes,
            disco: crate::disco(p),
            pasta: dir.to_string(),
            alvo,
            minutos: horas.get(app).map(|s| (s / 60) as u32),
            capa: m.and_then(|m| texto(m, "capa")),
            hero: m.and_then(|m| texto(m, "hero")),
            logo: m.and_then(|m| texto(m, "logo")),
            dev: m.and_then(|m| lista(m, "dev")),
            lancamento: m.and_then(|m| texto(m, "data")),
            instalar: (!id.is_empty()).then(|| format!("com.epicgames.launcher://apps/{ns}%3A{id}%3A{app}?action=install")),
            catalogo: (!id.is_empty()).then(|| id.to_string()),
            namespace: Some(ns.to_string()),
            ..Default::default()
        })
    }).collect()
}

fn montar_epic(recs: &[Value], horas: &HashMap<String, u64>, cache: &Map<String, Value>) -> Vec<Jogo> {
    let mut vistos = HashSet::new();
    recs.iter().filter_map(|r| {
        let (ns, id) = (r["namespace"].as_str()?, r["catalogItemId"].as_str()?);
        let app = r["appName"].as_str().filter(|a| !a.is_empty()).unwrap_or(id);
        let m = cache.get(&format!("epic:{id}"))?;
        if m["jogo"] != true { return None; }
        let nome = texto(m, "nome")?;
        if !vistos.insert(nome.to_lowercase()) { return None; }
        Some(Jogo {
            chave: format!("epic:{app}"), nome, launcher: "Epic", instalado: false,
            minutos: horas.get(app).map(|s| (s / 60) as u32),
            capa: texto(m, "capa"), hero: texto(m, "hero"), logo: texto(m, "logo"), dev: lista(m, "dev"), lancamento: texto(m, "data"),
            instalar: Some(format!("com.epicgames.launcher://apps/{ns}%3A{id}%3A{app}?action=install")), catalogo: Some(id.into()), namespace: Some(ns.into()),
            ..Default::default()
        })
    }).collect()
}

#[tauri::command(async)]
pub fn conta_epic() -> Result<Vec<Jogo>, String> {
    let eg = eglv2_dir();
    let Some(s) = lido("epic") else {
        if let Some(eg) = eg {
            let recs = eglv2_recs(&eg);
            if !recs.is_empty() {
                let cat = eglv2_catalogo(&eg);
                let cache_atual = meta();
                let seed: Vec<(String, Value)> = cat.iter()
                    .filter(|(id, _)| !cache_atual.contains_key(&format!("epic:{id}")))
                    .map(|(id, v)| (format!("epic:{id}"), v.clone()))
                    .collect();
                let cache = gravar_meta(seed);
                let horas = eglv2_horas(&eg);
                return Ok(montar_epic(&recs, &horas, &cache));
            }
        }
        return Err("Epic não conectada".into());
    };
    let j = epic_token(&[("grant_type", "refresh_token"), ("refresh_token", s["refresh"].as_str().unwrap_or(""))])
        .map_err(|e| format!("O login da Epic expirou, entre de novo em ⚙ > Conta ({e})"))?;
    let tk = j["access_token"].as_str().unwrap_or("").to_string();
    let conta = j["account_id"].as_str().unwrap_or("").to_string();

    // Biblioteca completa (paginada)
    let (mut recs, mut cursor) = (vec![], String::new());
    for _ in 0..100 {
        let p = get(&format!("{EPIC_LIB}/items"), &tk, &[("includeMetadata", "true"), ("cursor", &cursor)])?;
        recs.extend(p["records"].as_array().cloned().unwrap_or_default());
        match p["responseMetadata"]["nextCursor"].as_str() { Some(c) if !c.is_empty() && c != cursor => cursor = c.into(), _ => break }
    }
    recs.retain(|r| r["namespace"].as_str().is_some_and(|n| n != "ue") && r["catalogItemId"].is_string());

    // Horas registradas pela própria Epic
    let mut horas: HashMap<String, u64> = get(&format!("{EPIC_LIB}/playtime/account/{conta}/all"), &tk, &[]).ok()
        .and_then(|v| v.as_array().cloned()).unwrap_or_default().iter()
        .filter_map(|p| Some((p["artifactId"].as_str()?.to_string(), p["totalTime"].as_u64()?))).collect();

    // Complementa com os caches locais do EGL v2 (biblioteca, horas e catálogo)
    let mut cache = meta();
    if let Some(eg) = eg {
        for (app, t) in eglv2_horas(&eg) {
            horas.entry(app).and_modify(|v| *v = (*v).max(t)).or_insert(t);
        }
        let ja_ids: HashSet<String> = recs.iter().filter_map(|r| r["catalogItemId"].as_str().map(String::from)).collect();
        for r in eglv2_recs(&eg) {
            if let Some(id) = r["catalogItemId"].as_str() {
                if !ja_ids.contains(id) { recs.push(r); }
            }
        }
        let cat = eglv2_catalogo(&eg);
        let seed: Vec<(String, Value)> = cat.iter()
            .filter(|(id, _)| !cache.contains_key(&format!("epic:{id}")))
            .map(|(id, v)| (format!("epic:{id}"), v.clone()))
            .collect();
        cache = gravar_meta(seed);
    }

    // Nome, capas e detalhes pelo catálogo (só o que ainda não está no cache)
    let mut por_ns: HashMap<String, Vec<String>> = HashMap::new();
    for r in &recs {
        let id = r["catalogItemId"].as_str().unwrap_or("");
        if !cache.contains_key(&format!("epic:{id}")) {
            let list = por_ns.entry(r["namespace"].as_str().unwrap_or("").into()).or_default();
            if !list.iter().any(|x| x == id) { list.push(id.into()); }
        }
    }
    let grupos: Vec<(String, Vec<String>)> = por_ns.into_iter().flat_map(|(ns, ids)| ids.chunks(50).map(|c| (ns.clone(), c.to_vec())).collect::<Vec<_>>()).collect();
    let buscar = |ns: &str, slice: &[String]| -> Option<Value> {
        let mut qs: Vec<(&str, &str)> = slice.iter().map(|id| ("id", id.as_str())).collect();
        qs.extend_from_slice(&[("includeDLCDetails", "true"), ("includeMainGameDetails", "true"), ("country", "BR"), ("locale", "pt-BR")]);
        get(&format!("https://catalog-public-service-prod06.ol.epicgames.com/catalog/api/shared/namespace/{ns}/bulk/items"), &tk, &qs).ok()
    };
    let novos = paralelo(&grupos, |(ns, ids)| -> Vec<Value> {
        if let Some(v) = buscar(ns, ids) {
            return vec![v];
        }
        if ids.len() > 1 {
            return ids.iter().filter_map(|id| buscar(ns, std::slice::from_ref(id))).collect();
        }
        vec![]
    });
    let novos: Vec<(String, Value)> = novos.into_iter().flatten().filter_map(|m| m.as_object().cloned()).flatten().map(|(id, it)| (format!("epic:{id}"), resumo_epic(&it))).collect();
    let cache = gravar_meta(novos);

    Ok(montar_epic(&recs, &horas, &cache))
}

// ---------- GOG ----------
fn gog_token(pares: &[(&str, &str)]) -> Result<Value, String> {
    let mut r = ureq::get("https://auth.gog.com/token").query("client_id", GOG_ID).query("client_secret", GOG_SECRET).timeout(Duration::from_secs(20));
    for (k, v) in pares { r = r.query(k, v); }
    let j: Value = r.call().map_err(erro)?.into_json().map_err(|e| e.to_string())?;
    let rt = j["refresh_token"].as_str().ok_or("A GOG não devolveu o login")?;
    guardar("gog", &json!({ "refresh": rt, "conta": j["user_id"] }))?;
    Ok(j)
}

fn resumo_gog(v: &Value) -> Value {
    let link = |k: &str| v["_links"][k]["href"].as_str().map(|h| h.replace("{formatter}", ""));
    let dev: Vec<&str> = v["_embedded"]["developers"].as_array().into_iter().flatten().filter_map(|d| d["name"].as_str()).collect();
    let data = v["_embedded"]["product"]["globalReleaseDate"].as_str().map(|d| d.chars().take(10).collect::<String>());
    json!({ "capa": link("boxArtImage"), "hero": link("backgroundImage"), "logo": link("logo"), "dev": dev, "data": data })
}

#[tauri::command(async)]
pub fn conta_gog() -> Result<Vec<Jogo>, String> {
    let s = lido("gog").ok_or("GOG não conectada")?;
    let j = gog_token(&[("grant_type", "refresh_token"), ("refresh_token", s["refresh"].as_str().unwrap_or(""))])
        .map_err(|e| format!("O login da GOG expirou, entre de novo em ⚙ > Conta ({e})"))?;
    let tk = j["access_token"].as_str().unwrap_or("").to_string();

    let mut prods = vec![];
    for pg in 1..=100u64 {
        let p = get("https://embed.gog.com/account/getFilteredProducts", &tk, &[("mediaType", "1"), ("sortBy", "title"), ("page", &pg.to_string())])?;
        prods.extend(p["products"].as_array().cloned().unwrap_or_default());
        if pg >= p["totalPages"].as_u64().unwrap_or(1) { break; }
    }
    prods.retain(|p| p["id"].is_u64() && p["isGame"] != false);

    let cache = meta();
    let faltam: Vec<u64> = prods.iter().filter_map(|p| p["id"].as_u64()).filter(|id| !cache.contains_key(&format!("gog:{id}"))).collect();
    let novos: Vec<(String, Value)> = paralelo(&faltam, |id| api(format!("https://api.gog.com/v2/games/{id}?locale=pt-BR")).map(|v| (format!("gog:{id}"), resumo_gog(&v))))
        .into_iter().flatten().collect();
    let cache = gravar_meta(novos);

    Ok(prods.iter().filter_map(|p| {
        let id = p["id"].as_u64()?;
        let m = cache.get(&format!("gog:{id}")).cloned().unwrap_or_default();
        let img = p["image"].as_str().map(|i| format!("https:{i}"));
        Some(Jogo {
            chave: format!("gog:{id}"), nome: p["title"].as_str()?.trim().into(), launcher: "GOG", instalado: false,
            capa: texto(&m, "capa").or_else(|| img.as_ref().map(|i| format!("{i}_196.jpg"))),
            hero: texto(&m, "hero").or_else(|| img.as_ref().map(|i| format!("{i}.jpg"))),
            logo: texto(&m, "logo"), dev: lista(&m, "dev"), lancamento: texto(&m, "data"),
            instalar: Some("https://www.gog.com/account".into()),
            ..Default::default()
        })
    }).collect())
}

// ---------- Conquistas Epic & GOG (unificadas com Steam) ----------
#[tauri::command(async)]
pub fn conquistas_gog(id: String) -> Vec<(bool, String, String)> {
    let pid = id.strip_prefix("gog:").unwrap_or(&id);
    if pid.is_empty() || !pid.chars().all(|c| c.is_ascii_digit()) { return vec![]; }
    let Some(s) = lido("gog") else { return vec![] };
    let Ok(j) = gog_token(&[("grant_type", "refresh_token"), ("refresh_token", s["refresh"].as_str().unwrap_or(""))]) else { return vec![] };
    let tk = j["access_token"].as_str().unwrap_or("");
    let uid = j["user_id"].as_str().or_else(|| s["conta"].as_str()).unwrap_or("");
    if tk.is_empty() || uid.is_empty() { return vec![]; }
    let url = format!("https://gameplay.gog.com/clients/{pid}/users/{uid}/achievements");
    let Ok(r) = get(&url, tk, &[]) else { return vec![] };
    r["items"].as_array().into_iter().flatten().map(|a| {
        let feita = a["date_unlocked"].is_string() || a["unlocked"].as_bool() == Some(true);
        let nome = a["name"].as_str().unwrap_or("").to_string();
        let icon = a[if feita { "image_url_unlocked" } else { "image_url_locked" }].as_str().unwrap_or("").to_string();
        (feita, nome, icon)
    }).collect()
}

#[tauri::command(async)]
pub fn conquistas_epic(chave: String, namespace: Option<String>) -> Vec<(bool, String, String)> {
    let Some(s) = lido("epic") else { return vec![] };
    let Ok(j) = epic_token(&[("grant_type", "refresh_token"), ("refresh_token", s["refresh"].as_str().unwrap_or(""))]) else { return vec![] };
    let tk = j["access_token"].as_str().unwrap_or("");
    let uid = j["account_id"].as_str().unwrap_or("");
    let ns = namespace.filter(|x| !x.trim().is_empty()).unwrap_or_else(|| chave.strip_prefix("epic:").unwrap_or(&chave).to_string());
    if tk.is_empty() || uid.is_empty() || ns.is_empty() { return vec![]; }

    let defs_q = json!({
        "query": "query Achievement($sandboxId: String!, $locale: String!) { Achievement { productAchievementsRecordBySandbox(sandboxId: $sandboxId, locale: $locale) { achievements { achievement { name unlockedDisplayName lockedDisplayName unlockedIconLink lockedIconLink } } } } }",
        "variables": { "sandboxId": ns, "locale": "pt-BR" }
    });
    let defs = ureq::post("https://launcher.store.epicgames.com/graphql")
        .set("Authorization", &format!("Bearer {tk}"))
        .set("Content-Type", "application/json")
        .timeout(Duration::from_secs(15))
        .send_json(defs_q)
        .ok()
        .and_then(|r| r.into_json::<Value>().ok());

    let prog_q = json!({
        "query": "query PlayerAchievement($epicAccountId: String!, $sandboxId: String!) { PlayerAchievement { playerAchievementGameRecordsBySandbox(epicAccountId: $epicAccountId, sandboxId: $sandboxId) { records { achievements { achievementName progress unlockTime } } } } }",
        "variables": { "epicAccountId": uid, "sandboxId": ns }
    });
    let prog = ureq::post("https://launcher.store.epicgames.com/graphql")
        .set("Authorization", &format!("Bearer {tk}"))
        .set("Content-Type", "application/json")
        .timeout(Duration::from_secs(15))
        .send_json(prog_q)
        .ok()
        .and_then(|r| r.into_json::<Value>().ok());

    let unlocked: HashSet<String> = prog
        .as_ref()
        .and_then(|v| v["data"]["PlayerAchievement"]["playerAchievementGameRecordsBySandbox"]["records"].as_array())
        .into_iter().flatten()
        .flat_map(|r| r["achievements"].as_array().into_iter().flatten())
        .filter(|a| a["unlockTime"].is_string() || a["progress"].as_f64().unwrap_or(0.0) >= 1.0)
        .filter_map(|a| a["achievementName"].as_str().map(String::from))
        .collect();

    if let Some(arr) = defs
        .as_ref()
        .and_then(|v| v["data"]["Achievement"]["productAchievementsRecordBySandbox"]["achievements"].as_array())
    {
        let out: Vec<(bool, String, String)> = arr.iter().filter_map(|item| {
            let a = &item["achievement"];
            let code = a["name"].as_str()?;
            let feita = unlocked.contains(code);
            let nome = a[if feita { "unlockedDisplayName" } else { "lockedDisplayName" }]
                .as_str()
                .or_else(|| a["unlockedDisplayName"].as_str())
                .unwrap_or(code)
                .to_string();
            let icon = a[if feita { "unlockedIconLink" } else { "lockedIconLink" }]
                .as_str()
                .unwrap_or("")
                .to_string();
            Some((feita, nome, icon))
        }).collect();
        if !out.is_empty() {
            return out;
        }
    }

    // Fallback: statsproxy antigo
    let app = chave.strip_prefix("epic:").unwrap_or(&chave);
    let url = format!("https://stats-public-service-prod.ol.epicgames.com/statsproxy/api/statsv2/account/{uid}/namespace/{app}");
    let Ok(r) = get(&url, tk, &[]) else { return vec![] };
    r.as_array().into_iter().flatten().filter_map(|a| {
        let nome = a["name"].as_str()?.to_string();
        let feita = a["unlocked"].as_bool() == Some(true) || a["value"].as_u64().unwrap_or(0) > 0;
        Some((feita, nome, String::new()))
    }).collect()
}
