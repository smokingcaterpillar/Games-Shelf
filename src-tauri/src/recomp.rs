// Suporte a jogos recompilados (Recomps): catálogo, scan de pastas, mods e checagem de updates
use crate::{disco, Jogo};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

struct CatalogoItem {
    chaves: &'static [&'static str],
    nome: &'static str,
    console: &'static str,
    repo: &'static str,
    mods_url: &'static str,
}

const CATALOGO: &[CatalogoItem] = &[
    CatalogoItem {
        chaves: &[
            "longshot",
            "longshotbuilder",
            "ootrecompiled",
            "ocarinaoftimerecompiled",
            "zeldaootrecomp",
            "ootrecomp",
            "ocarinaoftimeremake",
            "ocarinaoftime",
            "hookshot",
            "redtunic",
        ],
        nome: "The Legend of Zelda: Ocarina of Time",
        console: "N64",
        repo: "Zelda64Recomp/Zelda64Recomp",
        mods_url: "https://thunderstore.io/c/zelda-64-recompiled/",
    },
    CatalogoItem {
        chaves: &["soh", "shipofharkinian", "shipwright"],
        nome: "The Legend of Zelda: Ocarina of Time",
        console: "N64",
        repo: "HarbourMasters/Shipwright",
        mods_url: "https://gamebanana.com/games/16121",
    },
    CatalogoItem {
        chaves: &[
            "zelda64recompiled",
            "majorasmaskrecompiled",
            "majorasmaskrecomp",
            "mmrecomp",
            "zelda64recomp",
        ],
        nome: "The Legend of Zelda: Majora's Mask",
        console: "N64",
        repo: "Zelda64Recomp/Zelda64Recomp",
        mods_url: "https://thunderstore.io/c/zelda-64-recompiled/",
    },
    CatalogoItem {
        chaves: &["2s2h", "2ship", "2ship2harkinian"],
        nome: "The Legend of Zelda: Majora's Mask",
        console: "N64",
        repo: "HarbourMasters/2ship2harkinian",
        mods_url: "https://gamebanana.com/games/20312",
    },
    CatalogoItem {
        chaves: &["starfox64recompiled", "starfox64recomp", "starship"],
        nome: "Star Fox 64",
        console: "N64",
        repo: "sonicdcer/Starfox64Recomp",
        mods_url: "https://thunderstore.io/c/star-fox-64-recompiled/",
    },
    CatalogoItem {
        chaves: &["unleashedrecomp", "sonicunleashedrecomp"],
        nome: "Sonic Unleashed",
        console: "Xbox 360",
        repo: "hedge-dev/UnleashedRecomp",
        mods_url: "https://gamebanana.com/games/21849",
    },
    CatalogoItem {
        chaves: &["goemon64recompiled", "goemon64recomp"],
        nome: "Mystical Ninja Starring Goemon",
        console: "N64",
        repo: "klorfmorf/Goemon64Recomp",
        mods_url: "https://thunderstore.io/c/goemon-64-recompiled/",
    },
    CatalogoItem {
        chaves: &["mariokart64recompiled", "mk64recomp", "spaghettikart"],
        nome: "Mario Kart 64",
        console: "N64",
        repo: "HarbourMasters/SpaghettiKart",
        mods_url: "https://gamebanana.com/games/22526",
    },
    CatalogoItem {
        chaves: &["sm64", "supermario64recomp", "render96"],
        nome: "Super Mario 64",
        console: "N64",
        repo: "sm64pc/sm64ex",
        mods_url: "https://gamebanana.com/games/8599",
    },
    CatalogoItem {
        chaves: &["dinosaurplanetrecomp", "dinorecomp"],
        nome: "Dinosaur Planet",
        console: "N64",
        repo: "Francessco121/dino-recomp",
        mods_url: "https://thunderstore.io/",
    },
    CatalogoItem {
        chaves: &["banjorecomp", "banjokazooierecomp"],
        nome: "Banjo-Kazooie",
        console: "N64",
        repo: "BanjoRecomp/BanjoRecomp",
        mods_url: "https://thunderstore.io/",
    },
    CatalogoItem {
        chaves: &["opengoal", "jakanddaxter", "jak1"],
        nome: "Jak and Daxter: The Precursor Legacy",
        console: "PS2",
        repo: "open-goal/jak-project",
        mods_url: "https://jakmods.dev/",
    },
    CatalogoItem {
        chaves: &["jak2", "jakii"],
        nome: "Jak II",
        console: "PS2",
        repo: "open-goal/jak-project",
        mods_url: "https://jakmods.dev/",
    },
    CatalogoItem {
        chaves: &["jak3"],
        nome: "Jak 3",
        console: "PS2",
        repo: "open-goal/jak-project",
        mods_url: "https://jakmods.dev/",
    },
    CatalogoItem {
        chaves: &["perfectdark", "pdx8664"],
        nome: "Perfect Dark",
        console: "N64",
        repo: "fgsfdsfgs/perfect_dark",
        mods_url: "https://github.com/fgsfdsfgs/perfect_dark/releases",
    },
    CatalogoItem {
        chaves: &["waverace64recomp"],
        nome: "Wave Race 64",
        console: "N64",
        repo: "",
        mods_url: "https://thunderstore.io/",
    },
    CatalogoItem {
        chaves: &["fzeroxrecomp"],
        nome: "F-Zero X",
        console: "N64",
        repo: "",
        mods_url: "https://thunderstore.io/",
    },
    CatalogoItem {
        chaves: &["drmario64recomp"],
        nome: "Dr. Mario 64",
        console: "N64",
        repo: "",
        mods_url: "https://thunderstore.io/",
    },
    CatalogoItem {
        chaves: &["dk64recomp"],
        nome: "Donkey Kong 64",
        console: "N64",
        repo: "",
        mods_url: "https://thunderstore.io/",
    },
    CatalogoItem {
        chaves: &["papermariorecomp"],
        nome: "Paper Mario",
        console: "N64",
        repo: "",
        mods_url: "https://thunderstore.io/",
    },
];

fn appdata() -> PathBuf {
    PathBuf::from(std::env::var("APPDATA").unwrap_or_default())
}

fn config_arq() -> PathBuf {
    appdata().join("biblioteca-jogos-recomps.json")
}

fn updates_arq() -> PathBuf {
    appdata().join("biblioteca-jogos-recomp-updates.json")
}

fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

fn slug(s: &str) -> String {
    let n = norm(s);
    if n.is_empty() { "recomp".into() } else { n }
}

fn nome_limpo(stem: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = stem.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if matches!(c, '_' | '-' | '.') {
            if !out.ends_with(' ') && !out.is_empty() {
                out.push(' ');
            }
            continue;
        }
        if i > 0 {
            let prev = chars[i - 1];
            let next_lower = chars.get(i + 1).is_some_and(|n| n.is_lowercase());
            if c.is_uppercase() && (prev.is_lowercase() || prev.is_ascii_digit() || (prev.is_uppercase() && next_lower)) {
                if !out.ends_with(' ') {
                    out.push(' ');
                }
            }
        }
        out.push(c);
    }
    let limpo = out.trim().to_string();
    if limpo.is_empty() { stem.into() } else { limpo }
}

fn buscar_catalogo(stem: &str, pasta_nome: &str) -> Option<&'static CatalogoItem> {
    let ns = norm(stem);
    let np = norm(pasta_nome);
    CATALOGO.iter().find(|it| {
        it.chaves.iter().any(|&c| ns == c || np == c)
    }).or_else(|| {
        CATALOGO.iter().find(|it| {
            it.chaves.iter().any(|&c| c.len() >= 5 && (ns.contains(c) || np.contains(c)))
        })
    })
}

fn adivinhar_console(texto: &str) -> &'static str {
    let t = texto.to_lowercase();
    let n = norm(&t);
    if t.contains("64") || t.contains("n64") {
        "N64"
    } else if t.contains("ps4") || t.contains("playstation 4") {
        "PS4"
    } else if t.contains("ps3") || t.contains("playstation 3") {
        "PS3"
    } else if t.contains("ps2") || t.contains("playstation 2") {
        "PS2"
    } else if t.contains("ps1") || t.contains("psx") || t.contains("playstation 1") {
        "PS1"
    } else if t.contains("vita") || t.contains("psv") {
        "PS Vita"
    } else if t.contains("xbox one") || n.contains("xboxone") || t.contains("xbone") {
        "Xbox One"
    } else if t.contains("360") || t.contains("xenon") {
        "Xbox 360"
    } else if t.contains("xbox") {
        "Xbox"
    } else if t.contains("wii u") || n.contains("wiiu") {
        "Wii U"
    } else if t.contains("wii") {
        "Wii"
    } else if t.contains("3ds") {
        "3DS"
    } else if t.contains("switch 2") || n.contains("switch2") {
        "Switch 2"
    } else if t.contains("switch") {
        "Switch"
    } else if t.contains("gamecube") || t.contains("dolphin") || n.contains("gc") {
        "GameCube"
    } else if t.contains("dreamcast") {
        "Dreamcast"
    } else {
        "PC Port"
    }
}

fn eh_exe_ignorado(nome: &str) -> bool {
    let l = nome.to_lowercase();
    if !l.ends_with(".exe") {
        return true;
    }
    const IGNORAR: &[&str] = &[
        "unins",
        "crash",
        "vc_redist",
        "vcredist",
        "dxsetup",
        "updater",
        "setup",
        "redist",
        "unitycrashhandler",
        "ue4prereq",
        "ueprereq",
        "launcher",
        "installer",
        "patcher",
        "manager",
        "builder",
        "helper",
        "configtool",
    ];
    IGNORAR.iter().any(|p| l.starts_with(p) || l.contains(p))
}

fn pasta_ignorada(nome: &str) -> bool {
    matches!(
        nome.to_lowercase().as_str(),
        "cache"
            | "tools"
            | "runtimes"
            | "sources"
            | "work"
            | "downloads"
            | "store"
            | "shader-store"
            | "shaders"
            | "logs"
            | "tmp"
            | "temp"
            | "profiles"
            | "saves"
            | "mods"
            | "node_modules"
            | ".git"
            | "version-locations"
    )
}

fn coletar_exes(dir: &Path, depth: u8, max_depth: u8, incluir_ignorados: bool, out: &mut Vec<(bool, bool, u64, u64, PathBuf)>) {
    if depth > max_depth {
        return;
    }
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_file() {
            let fname = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
            if !fname.to_lowercase().ends_with(".exe") {
                continue;
            }
            let ign = eh_exe_ignorado(&fname);
            if ign && !incluir_ignorados {
                continue;
            }
            let stem = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            let hit = !ign && buscar_catalogo(&stem, "").is_some();
            let meta = e.metadata().ok();
            let size = meta.as_ref().map_or(0, |m| m.len());
            let mtime = meta
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs());
            out.push((!ign, hit, mtime, size, p));
        } else if p.is_dir() && depth < max_depth {
            let dn = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
            if !pasta_ignorada(&dn) {
                coletar_exes(&p, depth + 1, max_depth, incluir_ignorados, out);
            }
        }
    }
}

fn achar_exe_principal(dir: &Path) -> Option<PathBuf> {
    let mut candidatos = vec![];
    coletar_exes(dir, 0, 4, false, &mut candidatos);
    if candidatos.is_empty() {
        // Fallback só se não houver nenhum .exe real em até 4 níveis
        coletar_exes(dir, 0, 1, true, &mut candidatos);
    }
    let em_versions = |p: &Path| {
        p.to_string_lossy().replace('/', "\\").to_lowercase().contains("\\versions\\")
    };
    candidatos.sort_by(|a, b| {
        // 1. Não-ignorado > ignorado  2. Match no catálogo  3. Mais recente se em versions/  4. Maior arquivo
        b.0.cmp(&a.0)
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| {
                let va = em_versions(&a.4);
                let vb = em_versions(&b.4);
                if va && vb {
                    b.2.cmp(&a.2)
                } else {
                    std::cmp::Ordering::Equal
                }
            })
            .then_with(|| b.3.cmp(&a.3))
    });
    candidatos.into_iter().next().map(|(_, _, _, _, p)| p)
}

fn achar_local_arte(dir: &Path) -> (Option<String>, Option<String>) {
    let achar = |bases: &[&str]| -> Option<String> {
        for b in bases {
            for ext in ["png", "jpg", "jpeg", "webp"] {
                let p = dir.join(format!("{b}.{ext}"));
                if p.is_file() {
                    return Some(p.to_string_lossy().into_owned());
                }
            }
        }
        None
    };
    (
        achar(&["cover", "capa", "boxart", "folder"]),
        achar(&["hero", "banner"]),
    )
}

fn achar_mods_pasta(pasta: &Path, exe: &Path) -> Option<PathBuf> {
    let p1 = pasta.join("mods");
    if p1.is_dir() {
        return Some(p1);
    }
    let p2 = pasta.join("data").join("profiles").join("default").join("mods");
    if p2.is_dir() {
        return Some(p2);
    }
    let profiles = pasta.join("data").join("profiles");
    if profiles.is_dir() {
        if let Some(m) = fs::read_dir(&profiles).into_iter().flatten().flatten().find_map(|e| {
            let cand = e.path().join("mods");
            cand.is_dir().then_some(cand)
        }) {
            return Some(m);
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let stem = exe.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let p3 = PathBuf::from(local).join(stem).join("mods");
        if p3.is_dir() {
            return Some(p3);
        }
    }
    None
}

fn raiz_jogo(exe: &Path) -> PathBuf {
    let mut raiz = exe.parent().unwrap_or_else(|| Path::new(".")).to_path_buf();
    let generica = |p: &Path| {
        let n = p.file_name().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
        let pai_vers = p
            .parent()
            .and_then(|pp| pp.file_name())
            .map(|x| x.to_string_lossy().to_lowercase())
            .is_some_and(|pn| matches!(pn.as_str(), "versions" | "builds"));
        pai_vers
            || matches!(
                n.as_str(),
                "bin"
                    | "bin64"
                    | "bin32"
                    | "binaries"
                    | "win64"
                    | "win32"
                    | "x64"
                    | "x86"
                    | "shipping"
                    | "retail"
                    | "data"
                    | "versions"
                    | "builds"
                    | "game"
                    | "app"
                    | "release"
            )
    };
    while generica(&raiz) {
        match raiz.parent() {
            Some(p) if p.parent().is_some() => raiz = p.to_path_buf(),
            _ => break,
        }
    }
    raiz
}

fn soma_bytes(p: &Path) -> u64 {
    fs::read_dir(p)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| match e.file_type() {
            Ok(t) if t.is_dir() => soma_bytes(&e.path()),
            Ok(t) if t.is_file() => e.metadata().map_or(0, |m| m.len()),
            _ => 0,
        })
        .sum()
}

fn montar_info(exe: &Path, raiz: &Path, origem: &str) -> Value {
    let stem = exe.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let pasta_nome = raiz.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let cat = buscar_catalogo(&stem, &pasta_nome);
    let combinado = format!("{stem} {pasta_nome}").to_lowercase();
    let is_recomp = cat.is_some() || combinado.contains("recomp") || combinado.contains("recompiled");

    let nome = match cat {
        Some(c) => c.nome.to_string(),
        None => {
            if matches!(stem.to_lowercase().as_str(), "game" | "launcher" | "start" | "play" | "client" | "app" | "main")
                && !pasta_nome.is_empty()
            {
                nome_limpo(&pasta_nome)
            } else {
                nome_limpo(&stem)
            }
        }
    };
    let console = match cat {
        Some(c) => c.console.to_string(),
        None if is_recomp => adivinhar_console(&combinado).to_string(),
        None => String::new(),
    };
    let repo = cat.map(|c| c.repo).unwrap_or("");
    let mods_url = cat.map(|c| c.mods_url).unwrap_or("");
    let mods_pasta = achar_mods_pasta(raiz, exe).map(|p| p.to_string_lossy().into_owned());
    let (local_capa, local_hero) = achar_local_arte(raiz);
    let bytes = if raiz.parent().is_none() {
        fs::metadata(exe).map_or(0, |m| m.len())
    } else {
        soma_bytes(raiz)
    };
    let chave_id = slug(&format!("{pasta_nome}_{stem}"));

    json!({
        "chave": format!("recomp:{chave_id}"),
        "nome": nome,
        "launcher": if is_recomp { "Recomp" } else { "Manual" },
        "is_recomp": is_recomp,
        "instalado": true,
        "caminho": exe.to_string_lossy(),
        "pasta": raiz.to_string_lossy(),
        "disco": disco(raiz),
        "bytes": bytes,
        "console": console,
        "repo": repo,
        "mods_url": mods_url,
        "mods_pasta": mods_pasta,
        "local_capa": local_capa,
        "local_hero": local_hero,
        "origem": origem,
    })
}

fn ler_pastas() -> Vec<String> {
    fs::read_to_string(config_arq())
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| {
            v["pastas"].as_array().map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .filter(|s| !s.trim().is_empty())
                    .collect()
            })
        })
        .unwrap_or_default()
}

#[tauri::command]
pub fn recomp_pastas() -> Vec<String> {
    ler_pastas()
}

#[tauri::command]
pub fn recomp_salvar_pastas(pastas: Vec<String>) -> Result<(), String> {
    let mut limpas: Vec<String> = vec![];
    for p in pastas {
        let t = p.trim().trim_matches('"').to_string();
        if t.is_empty() {
            continue;
        }
        if !limpas.iter().any(|x| x.eq_ignore_ascii_case(&t)) {
            limpas.push(t);
        }
    }
    fs::write(config_arq(), json!({ "pastas": limpas }).to_string()).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn recomp_varrer() -> Vec<Value> {
    let mut out = vec![];
    let mut vistos: Vec<String> = vec![];
    for base_str in ler_pastas() {
        let base = Path::new(&base_str);
        if !base.is_dir() {
            continue;
        }
        for e in fs::read_dir(base).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                if let Some(exe) = achar_exe_principal(&p) {
                    let norm_exe = exe.to_string_lossy().replace('/', "\\").to_lowercase();
                    if !vistos.contains(&norm_exe) {
                        vistos.push(norm_exe);
                        let mut v = montar_info(&exe, &p, "pasta");
                        v["launcher"] = json!("Recomp");
                        v["is_recomp"] = json!(true);
                        if v["console"].as_str().unwrap_or("").is_empty() {
                            v["console"] = json!(adivinhar_console(&v["nome"].as_str().unwrap_or("")));
                        }
                        out.push(v);
                    }
                }
            } else if p.is_file() {
                let fname = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
                if !eh_exe_ignorado(&fname) {
                    let norm_exe = p.to_string_lossy().replace('/', "\\").to_lowercase();
                    if !vistos.contains(&norm_exe) {
                        vistos.push(norm_exe);
                        let mut v = montar_info(&p, base, "pasta");
                        v["launcher"] = json!("Recomp");
                        v["is_recomp"] = json!(true);
                        if v["console"].as_str().unwrap_or("").is_empty() {
                            v["console"] = json!(adivinhar_console(&v["nome"].as_str().unwrap_or("")));
                        }
                        out.push(v);
                    }
                }
            }
        }
    }
    out
}

// Usado por extras::vigiar() para contar horas jogadas de Recomps escaneados
pub fn varrer_jogos_recomp() -> Vec<Jogo> {
    recomp_varrer()
        .into_iter()
        .filter_map(|v| {
            let chave = v["chave"].as_str()?.to_string();
            let nome = v["nome"].as_str()?.to_string();
            let pasta = v["pasta"].as_str().unwrap_or("").to_string();
            let alvo = v["caminho"].as_str().unwrap_or("").to_string();
            let d = disco(Path::new(&pasta));
            Some(Jogo {
                chave,
                nome,
                launcher: "Recomp",
                instalado: true,
                bytes: v["bytes"].as_u64(),
                disco: d,
                pasta,
                alvo,
                ..Default::default()
            })
        })
        .collect()
}

#[tauri::command(async)]
pub fn recomp_inspecionar(caminho: String) -> Result<Value, String> {
    let limpo = caminho.trim().trim_matches('"');
    let p = Path::new(limpo);
    if !p.exists() {
        return Err("Arquivo ou pasta não encontrado".into());
    }
    if p.is_dir() {
        let exe = achar_exe_principal(p).ok_or("Nenhum executável .exe encontrado na pasta")?;
        let raiz = raiz_jogo(&exe);
        let root_final = if raiz.starts_with(p) { p } else { &raiz };
        Ok(montar_info(&exe, root_final, "manual"))
    } else if limpo.to_lowercase().ends_with(".exe") && p.is_file() {
        let mut alvo_exe = p.to_path_buf();
        let stem_low = p.file_stem().unwrap_or_default().to_string_lossy().to_lowercase();
        let raiz = raiz_jogo(p);
        // Se o usuário soltar o launcher (ex.: LongshotLauncher.exe), tenta achar o .exe real do jogo ao lado/dentro da pasta
        if stem_low.contains("launcher") {
            let busca_dir = p.parent().unwrap_or(&raiz).to_path_buf();
            // Caso Launcher.exe ao lado da pasta do jogo
            let mut cands = vec![];
            coletar_exes(&busca_dir, 0, 5, false, &mut cands);
            cands.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| b.2.cmp(&a.2)).then_with(|| b.3.cmp(&a.3)));
            if let Some((_, _, _, _, real_exe)) = cands.into_iter().next() {
                alvo_exe = real_exe;
            }
        }
        let raiz_final = raiz_jogo(&alvo_exe);
        Ok(montar_info(&alvo_exe, &raiz_final, "manual"))
    } else {
        Err("Use um arquivo .exe ou uma pasta contendo o jogo".into())
    }
}

#[tauri::command(async)]
pub fn recomp_listar_exes(pasta: String) -> Vec<String> {
    let p = Path::new(pasta.trim());
    if !p.is_dir() {
        return vec![];
    }
    let mut cands = vec![];
    coletar_exes(p, 0, 4, true, &mut cands);
    cands.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| b.2.cmp(&a.2))
            .then_with(|| b.3.cmp(&a.3))
    });
    cands
        .into_iter()
        .take(25)
        .map(|(_, _, _, _, path)| path.to_string_lossy().into_owned())
        .collect()
}

#[tauri::command]
pub fn recomp_abrir_mods(pasta: String, exe: String) -> Result<(), String> {
    let p = Path::new(pasta.trim());
    let e = Path::new(exe.trim());
    let alvo = if let Some(m) = achar_mods_pasta(p, e) {
        m
    } else if p.is_dir() {
        let m = p.join("mods");
        fs::create_dir_all(&m).map_err(|err| err.to_string())?;
        m
    } else {
        return Err("Pasta do jogo não encontrada".into());
    };
    Command::new("explorer")
        .arg(alvo.to_string_lossy().replace('/', "\\"))
        .spawn()
        .map(|_| ())
        .map_err(|err| err.to_string())
}

#[tauri::command(async)]
pub fn recomp_update(repo: String) -> Value {
    let r = repo.trim();
    if r.is_empty() || !r.contains('/') {
        return Value::Null;
    }
    let agora = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let mut cache: Value = fs::read_to_string(updates_arq())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| json!({}));

    if let Some(entry) = cache.get(r) {
        let ts = entry["ts"].as_u64().unwrap_or(0);
        if agora.saturating_sub(ts) < 21600 {
            return entry["data"].clone();
        }
    }

    let url = format!("https://api.github.com/repos/{r}/releases/latest");
    let data = ureq::get(&url)
        .set("User-Agent", "Games-Shelf")
        .set("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(10))
        .call()
        .ok()
        .and_then(|resp| resp.into_json::<Value>().ok())
        .and_then(|j| {
            let tag = j["tag_name"].as_str()?;
            let html = j["html_url"].as_str()?;
            Some(json!({
                "tag": tag,
                "name": j["name"].as_str().unwrap_or(tag),
                "url": html,
                "published_at": j["published_at"].as_str().unwrap_or(""),
            }))
        })
        .unwrap_or(Value::Null);

    cache[r] = json!({ "ts": agora, "data": data });
    let _ = fs::write(updates_arq(), cache.to_string());
    data
}
