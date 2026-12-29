// Backend da aba Notícias: limpeza de texto, classificação, ISO 8601 e persistência de lidas
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::HashSet, fs, path::PathBuf, time::Duration};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum NewsPlatform {
    Steam,
    Epic,
    Gog,
    Manual,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum NewsCategory {
    Evento,
    Hotfix,
    Patch,
    Promocao,
    Devlog,
    Comunidade,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewsItem {
    pub id: String,
    pub game_id: String,
    pub game_name: String,
    pub platform: NewsPlatform,
    pub category: NewsCategory,
    pub title: String,
    pub body_paragraphs: Vec<String>,
    pub thumbnail_url: String,
    pub published_at: String,
    pub url: String,
    pub is_read: bool,
}

fn lidas_arq() -> PathBuf {
    PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("biblioteca-jogos-lidas.json")
}

fn carregar_lidas() -> HashSet<String> {
    fs::read_to_string(lidas_arq())
        .ok()
        .and_then(|t| serde_json::from_str::<Vec<String>>(&t).ok())
        .map(|v| v.into_iter().collect())
        .unwrap_or_default()
}

fn salvar_lidas(set: &HashSet<String>) -> Result<(), String> {
    let mut v: Vec<&String> = set.iter().collect();
    v.sort();
    fs::write(lidas_arq(), serde_json::to_string(&v).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

// Timestamp Unix -> ISO 8601 UTC (Howard Hinnant civil_from_days)
fn iso_utc(ts: u64) -> String {
    let secs_day = ts % 86_400;
    let h = secs_day / 3600;
    let m = (secs_day % 3600) / 60;
    let s = secs_day % 60;
    let z = (ts / 86_400) as i64 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let mut y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    if mo <= 2 { y += 1; }
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{m:02}:{s:02}Z")
}

// Remove prefixo duplicado "Nome do Jogo: " ou "Nome do Jogo - "
fn limpar_titulo(titulo: &str, jogo: &str) -> String {
    let t = titulo.trim();
    if !jogo.is_empty() {
        let lower_t = t.to_lowercase();
        let lower_j = jogo.to_lowercase();
        if lower_t.starts_with(&lower_j) {
            let resto = t[jogo.len()..].trim_start();
            for sep in [":", "-", "–", "—", "|"] {
                if let Some(r) = resto.strip_prefix(sep) {
                    let limpo = r.trim();
                    if !limpo.is_empty() {
                        return limpo.to_string();
                    }
                }
            }
        }
    }
    t.to_string()
}

// Remove blocos [tag]...[/tag] (ex.: [img], [previewyoutube]) e tags [...] / <...>
fn remover_bloco(mut s: String, abertura: &str, fechamento: &str) -> String {
    loop {
        let low = s.to_lowercase();
        let Some(ini) = low.find(abertura) else { break };
        if let Some(fim_rel) = low[ini..].find(fechamento) {
            let fim = ini + fim_rel + fechamento.len();
            s.replace_range(ini..fim, " ");
        } else {
            break;
        }
    }
    s
}

fn remover_tags(s: &str, abre: char, fecha: char) -> String {
    let mut out = String::with_capacity(s.len());
    let mut dentro = false;
    for c in s.chars() {
        if c == abre {
            dentro = true;
            out.push(' ');
        } else if c == fecha && dentro {
            dentro = false;
            out.push(' ');
        } else if !dentro {
            out.push(c);
        }
    }
    out
}

// Corrige pontuação colada ("XP!Enjoy" -> "XP! Enjoy") sem quebrar versões (0.4.0.2)
fn espacar_pontuacao(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len() + 8);
    for (i, &c) in chars.iter().enumerate() {
        out.push(c);
        if matches!(c, '!' | '?' | '.') {
            if let Some(&prox) = chars.get(i + 1) {
                let quebra = if c == '.' { prox.is_uppercase() } else { prox.is_alphabetic() };
                let ant = i.checked_sub(1).and_then(|k| chars.get(k)).copied().unwrap_or(' ');
                if quebra && !(c == '.' && ant.is_ascii_digit()) {
                    out.push(' ');
                }
            }
        }
    }
    out
}

fn limpar_paragrafos(raw: &str) -> Vec<String> {
    let mut s = raw.replace("\r\n", "\n").replace('\r', "\n");
    for tag in ["<br>", "<br/>", "<br />", "</p>", "</li>", "</h1>", "</h2>", "</h3>"] {
        s = s.replace(tag, "\n\n");
    }
    s = remover_bloco(s, "[img]", "[/img]");
    s = remover_bloco(s, "[previewyoutube", "[/previewyoutube]");
    s = remover_bloco(s, "[youtube", "[/youtube]");
    s = s.replace("{STEAM_CLAN_IMAGE}", "");
    s = remover_tags(&s, '[', ']');
    s = remover_tags(&s, '<', '>');
    s = s
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ");

    let mut pars = vec![];
    for bloco in s.split('\n') {
        let colapsado: String = bloco.split_whitespace().collect::<Vec<_>>().join(" ");
        let limpo = espacar_pontuacao(colapsado.trim());
        let limpo = limpo.trim().to_string();
        if limpo.len() >= 3 && !limpo.starts_with("http://") && !limpo.starts_with("https://") {
            pars.push(limpo);
        }
    }
    pars
}

fn classificar(titulo: &str) -> NewsCategory {
    let t = titulo.to_lowercase();
    if t.contains("hotfix") {
        NewsCategory::Hotfix
    } else if ["patch", "update", "version", "atualiza", "correç", "changelog", "notes", "build "]
        .iter()
        .any(|k| t.contains(k))
    {
        NewsCategory::Patch
    } else if ["devlog", "dev log", "roadmap", "behind the scenes", "diary", "diário"]
        .iter()
        .any(|k| t.contains(k))
    {
        NewsCategory::Devlog
    } else if ["sale", "% off", "discount", "promo", "desconto", "bundle", "free trial", "free weekend", "gratuito"]
        .iter()
        .any(|k| t.contains(k))
    {
        NewsCategory::Promocao
    } else if ["survey", "community", "comunidade", "roundup", "anniversary", "aniversário", "showcase", "recap"]
        .iter()
        .any(|k| t.contains(k))
    {
        NewsCategory::Comunidade
    } else {
        NewsCategory::Evento
    }
}

#[tauri::command(async)]
pub fn get_news(ids: Vec<u32>) -> Result<Vec<NewsItem>, String> {
    let lidas = carregar_lidas();
    let jogos = crate::listar_jogos();
    let mut itens = vec![];

    for id in ids.into_iter().take(24) {
        let url = format!("https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid={id}&count=10&maxlength=1400&feeds=steam_community_announcements");
        let Ok(r) = ureq::get(&url).timeout(Duration::from_secs(8)).call() else { continue };
        let Ok(j) = r.into_json::<Value>() else { continue };
        let game_name = jogos
            .iter()
            .find(|g| g.appid == Some(id))
            .map(|g| g.nome.clone())
            .unwrap_or_else(|| format!("App {id}"));

        for n in j["appnews"]["newsitems"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|n| {
                crate::pt_ou_en(&format!(
                    "{} {}",
                    n["title"].as_str().unwrap_or(""),
                    n["contents"].as_str().unwrap_or("")
                ))
            })
            .take(4)
        {
            let gid = n["gid"]
                .as_str()
                .map(String::from)
                .unwrap_or_else(|| format!("{id}_{}", n["date"].as_u64().unwrap_or(0)));
            let raw_title = n["title"].as_str().unwrap_or("");
            let title = limpar_titulo(raw_title, &game_name);
            let category = classificar(&title);
            let raw_body = n["contents"].as_str().unwrap_or("");
            let mut body_paragraphs = limpar_paragrafos(raw_body);
            if body_paragraphs.is_empty() && !raw_body.trim().is_empty() {
                body_paragraphs.push(raw_body.trim().to_string());
            }
            let ts = n["date"].as_u64().unwrap_or(0);
            let item_url = n["url"].as_str().unwrap_or("").to_string();
            let thumb = format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{id}/header.jpg");
            let is_read = lidas.contains(&gid);

            itens.push(NewsItem {
                id: gid,
                game_id: id.to_string(),
                game_name: game_name.clone(),
                platform: NewsPlatform::Steam,
                category,
                title,
                body_paragraphs,
                thumbnail_url: thumb,
                published_at: iso_utc(ts),
                url: item_url,
                is_read,
            });
        }
    }

    itens.sort_by(|a, b| b.published_at.cmp(&a.published_at));
    Ok(itens)
}

#[tauri::command]
pub fn mark_news_read(news_id: String) -> Result<(), String> {
    let mut lidas = carregar_lidas();
    if lidas.insert(news_id) {
        salvar_lidas(&lidas)?;
    }
    Ok(())
}
