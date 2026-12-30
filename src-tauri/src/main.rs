#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod extras;
mod contas;
mod artes;
mod noticias;
mod recomp;
mod thumbs;
use tauri::{menu::{Menu, MenuItem}, tray::TrayIconBuilder, Manager};
use serde::Serialize;
use serde_json::Value;
use std::{collections::HashMap, fs, path::{Path, PathBuf}, process::Command, time::Duration};
use winreg::{enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE}, RegKey};

#[derive(Serialize, Default)]
struct Jogo { chave: String, nome: String, launcher: &'static str, appid: Option<u32>, minutos: Option<u32>, instalado: bool, bytes: Option<u64>, disco: String, ultimo: u32, pasta: String, #[serde(skip)] alvo: String,
    // Jogos das contas Epic/GOG: imagens por URL, detalhes e link para instalar
    capa: Option<String>, hero: Option<String>, logo: Option<String>, dev: Option<Vec<String>>, lancamento: Option<String>, instalar: Option<String>,
    // Id do catálogo da Epic: liga o jogo instalado ao da conta
    catalogo: Option<String>,
    // Namespace/sandbox da Epic (usado para buscar conquistas via GraphQL)
    namespace: Option<String> }

// Horas que a própria Steam guarda no PC (não precisa de chave de API)
fn horas_steam(steam: &Path) -> HashMap<u32, (u32, u32)> {
    let mut m = HashMap::new();
    let Ok(users) = fs::read_dir(steam.join("userdata")) else { return m };
    for u in users.flatten() {
        let Ok(t) = fs::read_to_string(u.path().join("config/localconfig.vdf")) else { continue };
        let (mut pilha, mut chave) = (Vec::<String>::new(), String::new());
        for l in t.lines().map(str::trim) {
            if l == "{" { pilha.push(chave.clone()); continue; }
            if l == "}" { pilha.pop(); continue; }
            let p: Vec<&str> = l.split('"').collect();
            if p.len() >= 2 { chave = p[1].to_string(); }
            let n = pilha.len();
            if p.len() >= 4 && (p[1] == "Playtime" || p[1] == "LastPlayed") && n >= 2 && pilha[n - 2].eq_ignore_ascii_case("apps") {
                if let (Ok(id), Ok(min)) = (pilha[n - 1].parse::<u32>(), p[3].parse::<u32>()) {
                    let e = m.entry(id).or_insert((0, 0));
                    if p[1] == "Playtime" { e.0 = e.0.max(min) } else { e.1 = e.1.max(min) }
                }
            }
        }
    }
    m
}

fn steam() -> Vec<Jogo> {
    let Ok(dir) = steamlocate::SteamDir::locate() else { return vec![] };
    let horas = horas_steam(dir.path());
    let Ok(libs) = dir.libraries() else { return vec![] };
    let mut v = vec![];
    for lib in libs.flatten() {
        for app in lib.apps().flatten() {
            let id = app.app_id;
            if id == 228980 { continue; }
            v.push(Jogo { chave: format!("steam:{id}"), nome: app.name.clone().unwrap_or_else(|| app.install_dir.clone()), launcher: "Steam", appid: Some(id), minutos: horas.get(&id).map(|h| h.0), instalado: true, bytes: app.size_on_disk, disco: disco(lib.path()), ultimo: horas.get(&id).map_or(0, |h| h.1), pasta: lib.resolve_app_dir(&app).to_string_lossy().into(), alvo: format!("steam://rungameid/{id}"), ..Default::default() });
        }
    }
    v
}

fn epic() -> Vec<Jogo> {
    let mut v = contas::epic_eglv2();
    let norm = |s: &str| s.replace('/', "\\").to_lowercase();
    let ja_existe = |v: &[Jogo], chave: &str, cat: Option<&str>, pasta: &str| {
        let np = norm(pasta);
        v.iter().any(|x| x.chave == chave || (cat.is_some() && x.catalogo.as_deref() == cat) || (!np.is_empty() && norm(&x.pasta) == np))
    };

    let mut dirs = vec![PathBuf::from("C:\\ProgramData\\Epic\\EpicGamesLauncher\\Data")];
    if let Ok(p) = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Software\\Epic Games\\EpicGamesLauncher")
        .and_then(|k| k.get_value::<String, _>("AppDataPath"))
        .map(PathBuf::from)
    {
        dirs.insert(0, p);
    }
    if let Ok(p) = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey("SOFTWARE\\WOW6432Node\\Epic Games\\EpicGamesLauncher")
        .and_then(|k| k.get_value::<String, _>("AppDataPath"))
        .map(PathBuf::from)
    {
        dirs.insert(0, p);
    }

    for dados in dirs {
        for a in fs::read_dir(dados.join("Manifests")).into_iter().flatten().flatten() {
            let Ok(txt) = fs::read_to_string(a.path()) else { continue };
            let Ok(j) = serde_json::from_str::<Value>(txt.trim_start_matches('\u{feff}')) else { continue };
            let Some(app) = j["AppName"].as_str() else { continue };
            let Some(nome) = j["DisplayName"].as_str() else { continue };
            if j["AppCategories"].as_array().is_some_and(|c| c.iter().any(|x| x == "addons" || x == "engines" || x == "plugins")) { continue; }
            let loc = j["InstallLocation"].as_str().unwrap_or("");
            let cid = j["CatalogItemId"].as_str();
            let ns = j["CatalogNamespace"].as_str();
            let chave = format!("epic:{app}");
            if ja_existe(&v, &chave, cid, loc) { continue; }
            let alvo = match (ns, cid) {
                (Some(n), Some(c)) if !n.is_empty() && !c.is_empty() => format!("com.epicgames.launcher://apps/{n}%3A{c}%3A{app}?action=launch&silent=true"),
                _ => format!("com.epicgames.launcher://apps/{app}?action=launch&silent=true"),
            };
            v.push(Jogo { chave, nome: nome.into(), launcher: "Epic", appid: None, minutos: None, instalado: true, bytes: j["InstallSize"].as_u64(), disco: disco(Path::new(loc)), ultimo: 0, pasta: loc.into(), alvo, catalogo: cid.map(String::from), namespace: ns.map(String::from), ..Default::default() });
        }
    }

    // Lista de instalados do próprio launcher: cobre jogos sem manifesto
    let dat = PathBuf::from(std::env::var("ProgramData").unwrap_or_else(|_| "C:\\ProgramData".into())).join("Epic\\UnrealEngineLauncher\\LauncherInstalled.dat");
    if let Some(j) = fs::read_to_string(dat).ok().and_then(|t| serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}')).ok()) {
        for i in j["InstallationList"].as_array().into_iter().flatten() {
            let (Some(app), Some(loc)) = (i["AppName"].as_str(), i["InstallLocation"].as_str()) else { continue };
            let p = Path::new(loc);
            let chave = format!("epic:{app}");
            if i["NamespaceId"] == "ue" || !p.is_dir() || ja_existe(&v, &chave, None, loc) { continue; }
            let nome = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| app.into());
            v.push(Jogo { chave, nome, launcher: "Epic", instalado: true, disco: disco(p), pasta: loc.into(), alvo: format!("com.epicgames.launcher://apps/{app}?action=launch&silent=true"), ..Default::default() });
        }
    }
    v
}

fn gog() -> Vec<Jogo> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let Some(k) = ["SOFTWARE\\WOW6432Node\\GOG.com\\Games", "SOFTWARE\\GOG.com\\Games"].iter().find_map(|p| hklm.open_subkey(p).ok()) else { return vec![] };
    k.enum_keys().flatten().filter_map(|id| {
        let g = k.open_subkey(&id).ok()?;
        if !g.get_value::<String, _>("dependsOn").unwrap_or_default().is_empty() { return None; }
        let exe: String = g.get_value("exe").ok()?;
        Some(Jogo { chave: format!("gog:{id}"), nome: g.get_value("gameName").ok()?, launcher: "GOG", appid: None, minutos: None, instalado: true, bytes: None, disco: disco(Path::new(&exe)), ultimo: 0, pasta: Path::new(&exe).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(), alvo: exe, ..Default::default() })
    }).collect()
}

fn disco(p: &Path) -> String { p.to_string_lossy().chars().take(2).collect::<String>().to_uppercase() }

#[derive(Serialize)]
struct Disco { letra: String, total: u64, livre: u64 }

#[tauri::command(async)]
fn discos() -> Vec<Disco> {
    sysinfo::Disks::new_with_refreshed_list().iter().map(|d| Disco { letra: disco(d.mount_point()), total: d.total_space(), livre: d.available_space() }).collect()
}

#[tauri::command(async)]
fn listar_jogos() -> Vec<Jogo> { let mut v = steam(); v.extend(epic()); v.extend(gog()); let e = extras::varrer(&v); v.extend(e); v }

fn abrir_uri(u: &str) -> Result<(), String> {
    Command::new("rundll32").args(["url.dll,FileProtocolHandler", u]).spawn().map(|_| ()).map_err(|e| e.to_string())
}

static PLAY_WATCH_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn fechar_janela_para_jogo(app: tauri::AppHandle) {
    std::thread::spawn(move || {
        // Pequeno atraso para retornar Ok(()) ao JS e tocar o som de clique antes de destruir a janela
        std::thread::sleep(Duration::from_millis(220));
        let app_ui = app.clone();
        let _ = app.run_on_main_thread(move || {
            if let Some(w) = app_ui.get_webview_window("main") {
                let _ = w.destroy();
            }
        });
        #[cfg(windows)]
        {
            std::thread::sleep(Duration::from_millis(1200));
            win_opt::trim_memoria();
        }
    });
}

fn reabrir_apos_jogo(app: &tauri::AppHandle, gen: u64) {
    if PLAY_WATCH_GEN.load(std::sync::atomic::Ordering::SeqCst) != gen {
        return;
    }
    let app_ui = app.clone();
    let _ = app.run_on_main_thread(move || {
        abrir_ou_criar_janela(&app_ui);
    });
}

fn processo_na_pasta(pasta_norm: &str) -> bool {
    if pasta_norm.len() < 4 {
        return false;
    }
    let mut sys = sysinfo::System::new();
    sys.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::All,
        true,
        sysinfo::ProcessRefreshKind::nothing().with_exe(sysinfo::UpdateKind::OnlyIfNotSet),
    );
    sys.processes().values().any(|p| {
        p.exe().is_some_and(|e| {
            e.to_string_lossy()
                .replace('/', "\\")
                .to_lowercase()
                .starts_with(pasta_norm)
        })
    })
}

fn steam_rodando(appid: u32) -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let em_app = hkcu
        .open_subkey(format!("Software\\Valve\\Steam\\Apps\\{appid}"))
        .and_then(|k| k.get_value::<u32, _>("Running"))
        .is_ok_and(|v| v == 1);
    if em_app {
        return true;
    }
    hkcu.open_subkey("Software\\Valve\\Steam")
        .and_then(|k| k.get_value::<u32, _>("RunningAppID"))
        .is_ok_and(|v| v == appid)
}

fn vigiar_jogo_direto(app: tauri::AppHandle, mut child: std::process::Child, pasta: String) {
    let gen = PLAY_WATCH_GEN.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
    let pasta_norm = pasta.replace('/', "\\").to_lowercase();
    std::thread::spawn(move || {
        let _ = child.wait();
        // Grace para launchers/bootstrappers que encerram o processo inicial após abrir o executável real do jogo
        std::thread::sleep(Duration::from_secs(2));
        let mut ausente = 0u8;
        loop {
            if PLAY_WATCH_GEN.load(std::sync::atomic::Ordering::SeqCst) != gen {
                return;
            }
            if processo_na_pasta(&pasta_norm) {
                ausente = 0;
            } else {
                ausente += 1;
                if ausente >= 2 {
                    break;
                }
            }
            std::thread::sleep(Duration::from_secs(3));
        }
        reabrir_apos_jogo(&app, gen);
    });
}

fn vigiar_jogo_launcher(app: tauri::AppHandle, appid: Option<u32>, pasta: String) {
    let gen = PLAY_WATCH_GEN.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
    let pasta_norm = pasta.replace('/', "\\").to_lowercase();
    std::thread::spawn(move || {
        let esta_rodando = || appid.is_some_and(steam_rodando) || processo_na_pasta(&pasta_norm);
        // Fase 1: aguarda o jogo iniciar (até 120s)
        let mut iniciou = false;
        for _ in 0..60 {
            if PLAY_WATCH_GEN.load(std::sync::atomic::Ordering::SeqCst) != gen {
                return;
            }
            if esta_rodando() {
                iniciou = true;
                break;
            }
            std::thread::sleep(Duration::from_secs(2));
        }
        if !iniciou {
            return;
        }
        // Fase 2: aguarda o jogo fechar (2 checagens seguidas sem processo, ~6s)
        let mut ausente = 0u8;
        loop {
            if PLAY_WATCH_GEN.load(std::sync::atomic::Ordering::SeqCst) != gen {
                return;
            }
            if esta_rodando() {
                ausente = 0;
            } else {
                ausente += 1;
                if ausente >= 2 {
                    break;
                }
            }
            std::thread::sleep(Duration::from_secs(3));
        }
        reabrir_apos_jogo(&app, gen);
    });
}

#[tauri::command(async)]
fn jogar(app: tauri::AppHandle, chave: String) -> Result<(), String> {
    let j = listar_jogos().into_iter().find(|j| j.chave == chave).ok_or("jogo não encontrado")?;
    if j.launcher != "GOG" {
        abrir_uri(&j.alvo)?;
        fechar_janela_para_jogo(app.clone());
        vigiar_jogo_launcher(app, j.appid, j.pasta);
        return Ok(());
    }
    let exe = PathBuf::from(&j.alvo);
    let pasta = exe.parent().ok_or("pasta inválida")?;
    let child = Command::new(&exe).current_dir(pasta).spawn().map_err(|e| e.to_string())?;
    fechar_janela_para_jogo(app.clone());
    vigiar_jogo_direto(app, child, pasta.to_string_lossy().into_owned());
    Ok(())
}

#[tauri::command]
fn abrir(url: String) -> Result<(), String> {
    if url.starts_with("https://") || url.starts_with("com.epicgames.launcher://apps/") { abrir_uri(&url) } else { Err("endereço inválido".into()) }
}

fn api(url: String) -> Option<Value> { ureq::get(&url).timeout(Duration::from_secs(10)).call().ok()?.into_json().ok() }

fn credenciais(chave: &str) -> Result<String, String> {
    if chave.len() != 32 || !chave.chars().all(|c| c.is_ascii_hexdigit()) { return Err("Chave da Steam inválida".into()); }
    let dir = steamlocate::SteamDir::locate().map_err(|_| "Steam não encontrada")?;
    let conta = fs::read_dir(dir.path().join("userdata")).map_err(|_| "Conta não encontrada")?.flatten()
        .filter_map(|u| {
            let id: u64 = u.file_name().to_str()?.parse().ok()?;
            let m = fs::metadata(u.path().join("config/localconfig.vdf")).ok()?.modified().ok()?;
            (id > 0).then_some((m, id))
        }).max().ok_or("Conta não encontrada")?.1;
    Ok(format!("key={chave}&steamid={}", 76561197960265728u64 + conta))
}

#[tauri::command(async)]
fn possuidos(chave: String) -> Result<Vec<Jogo>, String> {
    let c = credenciais(&chave)?;
    let j = api(format!("https://api.steampowered.com/IPlayerService/GetOwnedGames/v1/?{c}&include_appinfo=1&include_played_free_games=1"))
        .ok_or("A Steam recusou o pedido: confira a chave e a internet")?;
    Ok(j["response"]["games"].as_array().into_iter().flatten().filter_map(|g| {
        let id = g["appid"].as_u64()? as u32;
        Some(Jogo { chave: format!("steam:{id}"), nome: g["name"].as_str()?.into(), launcher: "Steam", appid: Some(id), minutos: g["playtime_forever"].as_u64().map(|m| m as u32), instalado: false, bytes: None, disco: String::new(), ultimo: g["rtime_last_played"].as_u64().unwrap_or(0) as u32, pasta: String::new(), alvo: String::new(), ..Default::default() })
    }).collect())
}

#[tauri::command(async)]
fn conquistas(chave: String, id: u32) -> Vec<(bool, String, String)> {
    let Ok(c) = credenciais(&chave) else { return vec![] };
    let Some(p) = api(format!("https://api.steampowered.com/ISteamUserStats/GetPlayerAchievements/v1/?{c}&appid={id}")) else { return vec![] };
    let s = api(format!("https://api.steampowered.com/ISteamUserStats/GetSchemaForGame/v2/?key={chave}&appid={id}&l=brazilian")).unwrap_or_default();
    let schema = s["game"]["availableGameStats"]["achievements"].as_array();
    p["playerstats"]["achievements"].as_array().into_iter().flatten().map(|a| {
        let feita = a["achieved"].as_u64() == Some(1);
        let info = schema.and_then(|l| l.iter().find(|x| x["name"] == a["apiname"]));
        let t = |k: &str| info.and_then(|x| x[k].as_str()).unwrap_or("").to_string();
        (feita, t("displayName"), t(if feita { "icon" } else { "icongray" }))
    }).collect()
}

#[tauri::command]
fn instalar(id: u32) -> Result<(), String> { abrir_uri(&format!("steam://install/{id}")) }

#[tauri::command]
fn executar(app: tauri::AppHandle, caminho: String) -> Result<(), String> {
    let exe = PathBuf::from(&caminho);
    if !caminho.to_lowercase().ends_with(".exe") || !exe.is_file() { return Err("Arquivo .exe não encontrado".into()); }
    let pasta = exe.parent().ok_or("pasta inválida")?;
    let child = Command::new(&exe).current_dir(pasta).spawn().map_err(|e| e.to_string())?;
    fechar_janela_para_jogo(app.clone());
    vigiar_jogo_direto(app, child, pasta.to_string_lossy().into_owned());
    Ok(())
}

// Mantém textos em alfabeto latino (PT/EN), rejeitando posts majoritariamente em cirílico/CJK/árabe/tailandês
fn pt_ou_en(t: &str) -> bool {
    let mut total = 0usize;
    let mut non_latin = 0usize;
    for c in t.chars() {
        if c.is_alphabetic() {
            total += 1;
            if matches!(
                c,
                '\u{0400}'..='\u{052F}'
                    | '\u{0600}'..='\u{06FF}'
                    | '\u{0E00}'..='\u{0E7F}'
                    | '\u{3040}'..='\u{30FF}'
                    | '\u{3400}'..='\u{9FFF}'
                    | '\u{AC00}'..='\u{D7AF}'
            ) {
                non_latin += 1;
            }
        }
    }
    total == 0 || (non_latin * 100 / total) < 15
}

#[derive(Serialize)]
struct Noticia { appid: u32, titulo: String, url: String, resumo: String, data: u64 }

#[tauri::command(async)]
fn noticias(ids: Vec<u32>) -> Vec<Noticia> {
    let mut v = vec![];
    for id in ids.into_iter().take(20) {
        let url = format!("https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid={id}&count=10&maxlength=400&feeds=steam_community_announcements");
        let Ok(r) = ureq::get(&url).timeout(Duration::from_secs(8)).call() else { continue };
        let Ok(j) = r.into_json::<Value>() else { continue };
        for n in j["appnews"]["newsitems"].as_array().into_iter().flatten().filter(|n| pt_ou_en(&format!("{} {}", n["title"].as_str().unwrap_or(""), n["contents"].as_str().unwrap_or("")))).take(3) {
            let s = |c: &str| n[c].as_str().unwrap_or("").to_string();
            v.push(Noticia { appid: id, titulo: s("title"), url: s("url"), resumo: s("contents"), data: n["date"].as_u64().unwrap_or(0) });
        }
    }
    v.sort_by(|a, b| b.data.cmp(&a.data));
    v
}

// Capas direto do cache da Steam, inclusive nas subpastas usadas por jogos novos
fn achar(dir: &Path, nomes: &[&str]) -> Option<PathBuf> {
    nomes.iter().map(|n| dir.join(n)).find(|p| p.is_file()).or_else(|| {
        fs::read_dir(dir).ok()?.flatten().filter(|e| e.path().is_dir()).find_map(|e| achar(&e.path(), nomes))
    })
}

fn imagem(caminho: &str) -> Option<(Vec<u8>, &'static str, bool)> {
    if let Some(nome) = caminho.strip_prefix("/custom-bg/") {
        let p = artes::caminho_custom(nome)?;
        let (b, mime) = thumbs::servir_otimizado(&p, "bg")?;
        return Some((b, mime, true));
    }
    if let Some(nome) = caminho.strip_prefix("/custom/") {
        let p = artes::caminho_custom(nome)?;
        let tipo = if nome.contains("_hero.") {
            "hero"
        } else if nome.contains("_logo.") {
            "logo"
        } else {
            "capa"
        };
        let (b, mime) = thumbs::servir_otimizado(&p, tipo)?;
        return Some((b, mime, true));
    }
    let (id, tipo) = caminho.trim_start_matches('/').split_once('/')?;
    let id: u32 = id.parse().ok()?;
    let nomes: &[&str] = match tipo {
        "capa" => &["library_600x900.jpg", "library_capsule.jpg"],
        "hero" | "bg" => &["library_hero.jpg"],
        "header" => &["header.jpg", "library_header.jpg", "library_hero.jpg", "library_600x900.jpg", "library_capsule.jpg"],
        "logo" => &["logo.png"],
        _ => return None,
    };
    let cache = steamlocate::SteamDir::locate().ok()?.path().join("appcache/librarycache");
    let arq = achar(&cache.join(id.to_string()), nomes)
        .or_else(|| nomes.iter().map(|n| cache.join(format!("{id}_{n}"))).find(|p| p.is_file()))?;
    let (b, mime) = thumbs::servir_otimizado(&arq, tipo)?;
    Some((b, mime, false))
}

#[cfg(windows)]
mod win_opt {
    use std::{
        collections::HashSet,
        ffi::c_void,
        sync::atomic::{AtomicU64, Ordering},
    };
    use windows_core::Interface;

    const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
    const PROCESS_SET_QUOTA: u32 = 0x0000_0100;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x0000_1000;
    const EVENT_MODIFY_STATE: u32 = 0x0002;
    const INFINITE: u32 = 0xFFFF_FFFF;
    const WAKE_EVENT_NAME: &str = "Local\\GamesShelfWakeEvent";
    const INVALID_HANDLE_VALUE: *mut c_void = !0usize as *mut c_void;

    pub static FOCUS_GEN: AtomicU64 = AtomicU64::new(0);

    #[repr(C)]
    struct ProcessEntry32W {
        dw_size: u32,
        cnt_usage: u32,
        th32_process_id: u32,
        th32_default_heap_id: usize,
        th32_module_id: u32,
        cnt_threads: u32,
        th32_parent_process_id: u32,
        pc_pri_class_base: i32,
        dw_flags: u32,
        sz_exe_file: [u16; 260],
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateMutexW(attrs: *const c_void, initial_owner: i32, name: *const u16) -> *mut c_void;
        fn CreateEventW(attrs: *const c_void, manual_reset: i32, initial_state: i32, name: *const u16) -> *mut c_void;
        fn OpenEventW(desired_access: u32, inherit: i32, name: *const u16) -> *mut c_void;
        fn SetEvent(handle: *mut c_void) -> i32;
        fn WaitForSingleObject(handle: *mut c_void, ms: u32) -> u32;
        fn GetLastError() -> u32;
        fn GetCurrentProcess() -> *mut c_void;
        fn GetCurrentProcessId() -> u32;
        fn SetProcessWorkingSetSize(proc: *mut c_void, min: usize, max: usize) -> i32;
        fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> *mut c_void;
        fn Process32FirstW(snapshot: *mut c_void, entry: *mut ProcessEntry32W) -> i32;
        fn Process32NextW(snapshot: *mut c_void, entry: *mut ProcessEntry32W) -> i32;
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }

    #[link(name = "user32")]
    extern "system" {
        fn FindWindowW(class_name: *const u16, window_name: *const u16) -> *mut c_void;
        fn ShowWindow(hwnd: *mut c_void, cmd: i32) -> i32;
        fn SetForegroundWindow(hwnd: *mut c_void) -> i32;
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    // Mantém apenas 1 instância aberta; se já houver uma rodando, restaura a janela ou acorda o daemon da bandeja
    pub fn garantir_instancia_unica() -> Option<usize> {
        // SAFETY: nomes nulo-terminados válidos em UTF-16; handles retornados são checados e fechados ou mantidos até o fim do processo.
        unsafe {
            let name = wide("Local\\GamesShelfSingleInstanceMutex");
            let handle = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
            if GetLastError() == 183 {
                let title = wide("Games-Shelf");
                let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
                if !hwnd.is_null() {
                    ShowWindow(hwnd, 9); // SW_RESTORE
                    ShowWindow(hwnd, 5); // SW_SHOW
                    SetForegroundWindow(hwnd);
                }
                let ev_name = wide(WAKE_EVENT_NAME);
                let ev = OpenEventW(EVENT_MODIFY_STATE, 0, ev_name.as_ptr());
                if !ev.is_null() {
                    let _ = SetEvent(ev);
                    let _ = CloseHandle(ev);
                }
                return None;
            }
            Some(handle as usize)
        }
    }

    // Espera em kernel (0% CPU) pelo sinal de segunda instância para recriar a janela quando estiver na bandeja
    pub fn iniciar_listener_wake(app: tauri::AppHandle) {
        // SAFETY: cria evento auto-reset válido e move o handle como usize para a thread dedicada.
        let ev_addr = unsafe {
            let ev_name = wide(WAKE_EVENT_NAME);
            let ev = CreateEventW(std::ptr::null(), 0, 0, ev_name.as_ptr());
            if ev.is_null() {
                return;
            }
            ev as usize
        };
        std::thread::spawn(move || loop {
            // SAFETY: handle de evento criado acima e mantido aberto pelo ciclo de vida do processo.
            let res = unsafe { WaitForSingleObject(ev_addr as *mut c_void, INFINITE) };
            if res != 0 {
                break;
            }
            let app_ui = app.clone();
            let _ = app.run_on_main_thread(move || {
                crate::abrir_ou_criar_janela(&app_ui);
            });
        });
    }

    pub fn trim_memoria() {
        // SAFETY: GetCurrentProcess retorna pseudo-handle sempre válido; (MAX, MAX) solicita trim do working set.
        unsafe {
            let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
        }
    }

    // Reduz o working set do processo principal e de toda a árvore filha (msedgewebview2.exe)
    pub fn trim_arvore_memoria() {
        trim_memoria();
        // SAFETY: ProcessEntry32W segue o layout exato do Win32 com dw_size inicializado; todos os handles são fechados.
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap.is_null() || snap == INVALID_HANDLE_VALUE {
                return;
            }
            let mut pairs = Vec::with_capacity(256);
            let mut entry = ProcessEntry32W {
                dw_size: std::mem::size_of::<ProcessEntry32W>() as u32,
                cnt_usage: 0,
                th32_process_id: 0,
                th32_default_heap_id: 0,
                th32_module_id: 0,
                cnt_threads: 0,
                th32_parent_process_id: 0,
                pc_pri_class_base: 0,
                dw_flags: 0,
                sz_exe_file: [0u16; 260],
            };
            if Process32FirstW(snap, &mut entry) != 0 {
                loop {
                    pairs.push((entry.th32_process_id, entry.th32_parent_process_id));
                    entry.dw_size = std::mem::size_of::<ProcessEntry32W>() as u32;
                    if Process32NextW(snap, &mut entry) == 0 {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);

            let root = GetCurrentProcessId();
            let mut tree = HashSet::new();
            tree.insert(root);
            loop {
                let mut added = false;
                for &(pid, ppid) in &pairs {
                    if tree.contains(&ppid) && tree.insert(pid) {
                        added = true;
                    }
                }
                if !added {
                    break;
                }
            }
            tree.remove(&root);

            for pid in tree {
                let h = OpenProcess(PROCESS_SET_QUOTA | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
                if !h.is_null() {
                    let _ = SetProcessWorkingSetSize(h, usize::MAX, usize::MAX);
                    let _ = CloseHandle(h);
                }
            }
        }
    }

    pub fn definir_nivel_memoria(w: &tauri::WebviewWindow, baixo: bool) {
        let _ = w.with_webview(move |wv| {
            // SAFETY: chamada na thread de UI do WebView2 via with_webview com cast COM checado.
            unsafe {
                if let Ok(core) = wv.controller().CoreWebView2() {
                    if let Ok(c19) = core.cast::<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_19>() {
                        let lvl = if baixo {
                            webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
                        } else {
                            webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
                        };
                        let _ = c19.SetMemoryUsageTargetLevel(lvl);
                    }
                }
            }
        });
    }

    #[allow(dead_code)]
    pub fn suspender_wv(w: &tauri::WebviewWindow) {
        definir_nivel_memoria(w, true);
        let _ = w.with_webview(|wv| {
            // SAFETY: chamada na thread de UI do WebView2; TrySuspend dispara trim da árvore ao concluir.
            unsafe {
                if let Ok(core) = wv.controller().CoreWebView2() {
                    if let Ok(c3) = core.cast::<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3>() {
                        let h = webview2_com::TrySuspendCompletedHandler::create(Box::new(|_res, _ok| {
                            trim_arvore_memoria();
                            Ok(())
                        }));
                        let _ = c3.TrySuspend(&h);
                    }
                }
            }
        });
        trim_arvore_memoria();
    }

    pub fn retomar_wv(w: &tauri::WebviewWindow) {
        let _ = w.with_webview(|wv| {
            // SAFETY: chamada na thread de UI do WebView2 com cast COM checado.
            unsafe {
                if let Ok(core) = wv.controller().CoreWebView2() {
                    if let Ok(c3) = core.cast::<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3>() {
                        let _ = c3.Resume();
                    }
                }
            }
        });
        // Mantém o alvo de memória LOW mesmo em foco para evitar acúmulo de caches de bitmap/V8
        definir_nivel_memoria(w, true);
    }

    pub fn agendar_trim_pos_foco(w: tauri::WebviewWindow) {
        let gen = FOCUS_GEN.fetch_add(1, Ordering::SeqCst) + 1;
        definir_nivel_memoria(&w, true);
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(4000));
            if FOCUS_GEN.load(Ordering::SeqCst) == gen {
                trim_arvore_memoria();
            }
        });
    }

    pub fn agendar_trim_fundo(w: tauri::WebviewWindow) {
        let gen = FOCUS_GEN.fetch_add(1, Ordering::SeqCst) + 1;
        definir_nivel_memoria(&w, true);
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(1200));
            if FOCUS_GEN.load(Ordering::SeqCst) == gen {
                trim_arvore_memoria();
            }
        });
    }
}

#[tauri::command]
fn otimizar_memoria(w: tauri::WebviewWindow) {
    #[cfg(windows)]
    {
        win_opt::definir_nivel_memoria(&w, true);
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_millis(150));
            win_opt::trim_arvore_memoria();
        });
    }
    #[cfg(not(windows))]
    let _ = w;
}

fn agendar_assentar_janela(w: tauri::WebviewWindow) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(5));
        #[cfg(windows)]
        win_opt::definir_nivel_memoria(&w, true);
        std::thread::sleep(Duration::from_secs(1));
        #[cfg(windows)]
        win_opt::trim_arvore_memoria();
    });
}

pub fn abrir_ou_criar_janela(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        #[cfg(windows)]
        win_opt::retomar_wv(&w);
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    if let Some(cfg) = app.config().app.windows.first() {
        if let Ok(w) = tauri::WebviewWindowBuilder::from_config(app, cfg).and_then(|b| b.build()) {
            let _ = w.show();
            let _ = w.set_focus();
            agendar_assentar_janela(w);
        }
    }
}

fn main() {
    #[cfg(windows)]
    let _inst_guard = match win_opt::garantir_instancia_unica() {
        Some(h) => h,
        None => return,
    };

    if std::env::var_os("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").is_none() {
        std::env::set_var(
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
            "--disable-background-networking --disable-component-update --disable-domain-reliability --disable-sync --no-first-run --disable-default-apps --disable-extensions --disable-breakpad --disable-crash-reporter --disable-speech-api --disable-print-preview --disable-gpu-memory-buffer-video-frames --renderer-process-limit=1 --disk-cache-size=1 --media-cache-size=1 --disable-gpu-shader-disk-cache --enable-low-end-device-mode --force-gpu-mem-available-mb=128 --js-flags=--max-old-space-size=32,--optimize-for-size --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,Translate,OptimizationHints,MediaRouter,DialMediaRouteProvider,AutofillServerCommunication,InterestFeedContentSuggestions",
        );
    }

    tauri::Builder::default()
        .register_uri_scheme_protocol("capa", |_ctx, req| {
            let r = tauri::http::Response::builder();
            match imagem(req.uri().path()) {
                Some((b, mime, _is_custom)) => r
                    .header("Content-Type", mime)
                    .header("Cache-Control", "public, max-age=3600")
                    .body(b),
                None => r.status(404).body(Vec::new()),
            }
            .unwrap()
        })
        .invoke_handler(tauri::generate_handler![listar_jogos, jogar, abrir, noticias, possuidos, conquistas, instalar, executar, discos, extras::sessoes, extras::detalhe, extras::promocoes, extras::abrir_pasta, extras::tela_cheia, extras::iniciar_com_windows, contas::entrar, contas::epic_codigo, contas::contas, contas::sair, contas::conta_epic, contas::conta_gog, artes::sgdb_status, artes::sgdb_salvar, artes::sgdb_buscar_jogos, artes::sgdb_buscar_artes, artes::artes_personalizadas, artes::arte_definir, artes::arte_limpar, artes::auto_arte, artes::web_buscar_artes, artes::arte_definir_bytes, extras::medir_jogo, noticias::get_news, noticias::news_cache_ler, noticias::news_cache_salvar, noticias::mark_news_read, extras::avaliacoes, extras::hltb, extras::igdb_status, extras::igdb_salvar, extras::igdb_cache, extras::igdb_modos, extras::steam_modos, extras::nexus_url, contas::conquistas_epic, contas::conquistas_gog, recomp::recomp_pastas, recomp::recomp_salvar_pastas, recomp::recomp_varrer, recomp::recomp_inspecionar, recomp::recomp_listar_exes, recomp::recomp_abrir_mods, recomp::recomp_update, otimizar_memoria])
        .setup(|app| {
            #[cfg(windows)]
            win_opt::iniciar_listener_wake(app.handle().clone());

            let a = MenuItem::with_id(app, "abrir", "Abrir", true, None::<&str>)?;
            let s = MenuItem::with_id(app, "sair", "Sair", true, None::<&str>)?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&Menu::with_items(app, &[&a, &s])?)
                .on_menu_event(|app, e| {
                    if e.id.as_ref() == "sair" {
                        app.exit(0)
                    } else {
                        abrir_ou_criar_janela(app);
                    }
                })
                .on_tray_icon_event(|tray, e| {
                    if let tauri::tray::TrayIconEvent::Click {
                        button: tauri::tray::MouseButton::Left,
                        button_state: tauri::tray::MouseButtonState::Up,
                        ..
                    } = e
                    {
                        abrir_ou_criar_janela(tray.app_handle());
                    }
                })
                .build(app)?;

            std::thread::spawn(thumbs::limpar_cache_excedente);

            if std::env::args().any(|x| x == "--bandeja") {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.destroy();
                }
                #[cfg(windows)]
                std::thread::spawn(|| {
                    std::thread::sleep(Duration::from_secs(1));
                    win_opt::trim_memoria();
                });
            } else if let Some(w) = app.get_webview_window("main") {
                agendar_assentar_janela(w);
            }
            extras::vigiar();
            Ok(())
        })
        .on_window_event(|w, e| match e {
            tauri::WindowEvent::CloseRequested { .. } if w.label() == "main" => {
                // Deixa o Tauri destruir a janela e encerrar todos os processos msedgewebview2.exe;
                // RunEvent::ExitRequested mantém apenas o processo Rust na bandeja (~1–3 MB).
                #[cfg(windows)]
                std::thread::spawn(|| {
                    std::thread::sleep(Duration::from_millis(1200));
                    win_opt::trim_memoria();
                });
            }
            tauri::WindowEvent::Focused(true) if w.label() == "main" => {
                #[cfg(windows)]
                if let Some(wv) = w.app_handle().get_webview_window("main") {
                    win_opt::retomar_wv(&wv);
                    win_opt::agendar_trim_pos_foco(wv);
                }
            }
            tauri::WindowEvent::Focused(false) if w.label() == "main" => {
                #[cfg(windows)]
                if let Some(wv) = w.app_handle().get_webview_window("main") {
                    win_opt::agendar_trim_fundo(wv);
                }
            }
            // Arrastar .exe para a janela adiciona o jogo
            tauri::WindowEvent::DragDrop(d) => {
                let js = match d {
                    tauri::DragDropEvent::Enter { .. } => "window.arrastando&&arrastando(true)".to_string(),
                    tauri::DragDropEvent::Leave => "window.arrastando&&arrastando(false)".to_string(),
                    tauri::DragDropEvent::Drop { paths, .. } => format!("window.soltarArquivos&&soltarArquivos({})", serde_json::to_string(paths).unwrap_or_else(|_| "[]".into())),
                    _ => return,
                };
                if let Some(wv) = w.app_handle().get_webview_window("main") { let _ = wv.eval(&js); }
            }
            _ => {}
        })
        .build(tauri::generate_context!())
        .expect("erro ao iniciar o app")
        .run(|_app, event| {
            if let tauri::RunEvent::ExitRequested { code: None, api, .. } = event {
                api.prevent_exit();
            }
        });
}
