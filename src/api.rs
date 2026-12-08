use serde_json::{json, Value};
use std::collections::HashSet;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Status {
    HasLogo,
    Fallback,
    Localized,
    NoneAnywhere,
    Done,
    Error,
    /// Fallback logo found but the user chose to skip it.
    Ignored,
}

#[derive(Clone)]
pub struct Item {
    pub id: String,
    pub title: String,
    pub year: String,
    pub status: Status,
    pub full_url: String,
    pub preview: String,
    pub source: String,
    pub anime: bool,
    pub note: String,
    /// Library key, date added (epoch s) and Plex path of the logo currently in Plex (if any).
    pub lib: String,
    pub added: u64,
    pub cur: String,
}

#[derive(Clone)]
pub struct LogEntry {
    pub t: String,
    pub kind: &'static str,
    pub ok: bool,
    pub msg: String,
}

pub enum Msg {
    Libraries(Vec<(String, String)>),
    Item(Item),
    ScanStart(usize),
    Progress(usize, usize, String),
    ScanDone,
    Applied(String, Status, String),
    Log(LogEntry),
    Monitor(String, Item),
    MonState(String),
    Fail(String),
    Idle,
    Test(String, bool, String),
}

#[derive(Clone)]
pub struct Cfg {
    pub plex_url: String,
    pub token: String,
    pub tmdb_key: String,
    pub lang: String,
    pub fallback_lang: String,
    pub original: bool,
    pub accept_neutral: bool,
    pub force: bool,
    pub anime: bool,
    pub fanart_key: String,
    pub shoko_url: String,
    pub shoko_key: String,
    pub interval_min: u32,
    pub port: u16,
    pub delay_s: u32,
    pub auto_apply: bool,
    pub sonarr_url: String,
    pub sonarr_key: String,
    pub radarr_url: String,
    pub radarr_key: String,
    pub servarr_cache: bool,
    pub public_url: String,
    pub cache_days: u32,
    pub prefer_fallback: bool,
    /// Also apply the library-language logo when it exists on TMDB but Plex did not take it.
    pub apply_localized: bool,
    pub webhook_secret: String,
    pub ui_lang: String,
    /// Comma-separated library names or keys to follow (empty = all).
    pub libraries: String,
    pub scan_on_start: bool,
    pub scan_every_h: u32,
    pub web_port: u16,
    pub web_user: String,
    pub web_password: String,
    pub notify_discord: String,
    pub notify_ntfy: String,
    pub notify_telegram_token: String,
    pub notify_telegram_chat: String,
    pub notify_applied: bool,
    pub notify_missing: bool,
}

impl Default for Cfg {
    fn default() -> Self {
        Cfg {
            plex_url: "http://127.0.0.1:32400".into(),
            token: String::new(),
            tmdb_key: String::new(),
            lang: "fr".into(),
            fallback_lang: "en".into(),
            original: false,
            accept_neutral: true,
            force: false,
            anime: false,
            fanart_key: String::new(),
            shoko_url: String::new(),
            shoko_key: String::new(),
            interval_min: 10,
            port: 8765,
            delay_s: 60,
            auto_apply: true,
            sonarr_url: String::new(),
            sonarr_key: String::new(),
            radarr_url: String::new(),
            radarr_key: String::new(),
            servarr_cache: true,
            public_url: String::new(),
            cache_days: 7,
            prefer_fallback: false,
            apply_localized: false,
            webhook_secret: String::new(),
            ui_lang: "en".into(),
            libraries: String::new(),
            scan_on_start: true,
            scan_every_h: 0,
            web_port: 8766,
            web_user: "admin".into(),
            web_password: String::new(),
            notify_discord: String::new(),
            notify_ntfy: String::new(),
            notify_telegram_token: String::new(),
            notify_telegram_chat: String::new(),
            notify_applied: true,
            notify_missing: false,
        }
    }
}

fn cfg_path() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(std::path::PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config")))?;
    Some(base.join("clearlogo-fallback").join("config.json"))
}

/// Folder holding the settings, the TMDB cache and the log.
pub fn data_dir() -> Option<std::path::PathBuf> {
    cfg_path().and_then(|p| p.parent().map(|d| d.to_path_buf()))
}

fn log_to_file(line: &str) {
    use std::io::Write;
    static F: OnceLock<Mutex<Option<std::fs::File>>> = OnceLock::new();
    let m = F.get_or_init(|| {
        let f = data_dir().and_then(|d| {
            let _ = std::fs::create_dir_all(&d);
            let p = d.join("journal.log");
            if std::fs::metadata(&p).map(|m| m.len() > 5_000_000).unwrap_or(false) {
                let _ = std::fs::rename(&p, d.join("journal.old.log"));
            }
            std::fs::OpenOptions::new().create(true).append(true).open(p).ok()
        });
        Mutex::new(f)
    });
    if let Some(f) = m.lock().unwrap().as_mut() {
        let _ = writeln!(f, "{line}");
    }
}

impl Cfg {
    pub fn load() -> Cfg {
        let mut c = Cfg::default();
        if let Some(v) = cfg_path().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| serde_json::from_str::<Value>(&s).ok()) {
            let s = |k: &str, d: &mut String| {
                if let Some(x) = v[k].as_str() {
                    *d = x.to_string()
                }
            };
            s("plex_url", &mut c.plex_url);
            s("token", &mut c.token);
            s("tmdb_key", &mut c.tmdb_key);
            s("lang", &mut c.lang);
            s("fallback_lang", &mut c.fallback_lang);
            c.original = v["original"].as_bool().unwrap_or(c.original);
            c.accept_neutral = v["accept_neutral"].as_bool().unwrap_or(c.accept_neutral);
            s("fanart_key", &mut c.fanart_key);
            s("shoko_url", &mut c.shoko_url);
            s("shoko_key", &mut c.shoko_key);
            s("sonarr_url", &mut c.sonarr_url);
            s("sonarr_key", &mut c.sonarr_key);
            s("radarr_url", &mut c.radarr_url);
            s("radarr_key", &mut c.radarr_key);
            s("public_url", &mut c.public_url);
            s("webhook_secret", &mut c.webhook_secret);
            s("ui_lang", &mut c.ui_lang);
            s("libraries", &mut c.libraries);
            s("web_user", &mut c.web_user);
            s("web_password", &mut c.web_password);
            s("notify_discord", &mut c.notify_discord);
            s("notify_ntfy", &mut c.notify_ntfy);
            s("notify_telegram_token", &mut c.notify_telegram_token);
            s("notify_telegram_chat", &mut c.notify_telegram_chat);
            c.notify_applied = v["notify_applied"].as_bool().unwrap_or(c.notify_applied);
            c.notify_missing = v["notify_missing"].as_bool().unwrap_or(c.notify_missing);
            c.scan_on_start = v["scan_on_start"].as_bool().unwrap_or(c.scan_on_start);
            c.scan_every_h = v["scan_every_h"].as_u64().unwrap_or(c.scan_every_h as u64) as u32;
            c.web_port = v["web_port"].as_u64().unwrap_or(c.web_port as u64) as u16;
            c.prefer_fallback = v["prefer_fallback"].as_bool().unwrap_or(c.prefer_fallback);
            c.apply_localized = v["apply_localized"].as_bool().unwrap_or(c.apply_localized);
            c.servarr_cache = v["servarr_cache"].as_bool().unwrap_or(c.servarr_cache);
            c.cache_days = v["cache_days"].as_u64().unwrap_or(c.cache_days as u64) as u32;
            c.force = v["force"].as_bool().unwrap_or(c.force);
            c.anime = v["anime"].as_bool().unwrap_or(c.anime);
            c.auto_apply = v["auto_apply"].as_bool().unwrap_or(c.auto_apply);
            c.interval_min = v["interval_min"].as_u64().unwrap_or(c.interval_min as u64) as u32;
            c.port = v["port"].as_u64().unwrap_or(c.port as u64) as u16;
            c.delay_s = v["delay_s"].as_u64().unwrap_or(c.delay_s as u64) as u32;
        }
        c
    }
    pub fn save(&self) {
        if let Some(p) = cfg_path() {
            let _ = std::fs::create_dir_all(p.parent().unwrap());
            let v = json!({"plex_url":self.plex_url,"token":self.token,"tmdb_key":self.tmdb_key,"lang":self.lang,"fallback_lang":self.fallback_lang,"original":self.original,"accept_neutral":self.accept_neutral,"force":self.force,
                "anime":self.anime,"fanart_key":self.fanart_key,"shoko_url":self.shoko_url,"shoko_key":self.shoko_key,
                "interval_min":self.interval_min,"port":self.port,"delay_s":self.delay_s,"auto_apply":self.auto_apply,"sonarr_url":self.sonarr_url,"sonarr_key":self.sonarr_key,"radarr_url":self.radarr_url,"radarr_key":self.radarr_key,"servarr_cache":self.servarr_cache,"public_url":self.public_url,"cache_days":self.cache_days,"prefer_fallback":self.prefer_fallback,"apply_localized":self.apply_localized,"webhook_secret":self.webhook_secret,"ui_lang":self.ui_lang,"libraries":self.libraries,"scan_on_start":self.scan_on_start,"scan_every_h":self.scan_every_h,"web_port":self.web_port,"web_user":self.web_user,"web_password":self.web_password,"notify_discord":self.notify_discord,"notify_ntfy":self.notify_ntfy,"notify_telegram_token":self.notify_telegram_token,"notify_telegram_chat":self.notify_telegram_chat,"notify_applied":self.notify_applied,"notify_missing":self.notify_missing});
            write_private(&p, v.to_string().as_bytes());
        }
    }
}

/// Writes a file atomically, readable by the owner only (the file contains keys).
fn write_private(p: &std::path::Path, data: &[u8]) {
    let tmp = p.with_extension("tmp");
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        if let Ok(mut f) = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&tmp) {
            let _ = f.write_all(data);
        }
    }
    #[cfg(not(unix))]
    let _ = std::fs::write(&tmp, data);
    let _ = std::fs::rename(&tmp, p);
}

#[derive(Clone)]
pub struct Env {
    pub tx: Sender<Msg>,
    pub repaint: Arc<dyn Fn() + Send + Sync>,
    pub cfg: Cfg,
}

impl Env {
    pub fn log(&self, kind: &'static str, ok: bool, msg: impl Into<String>) {
        let mut msg: String = msg.into();
        for k in [&self.cfg.token, &self.cfg.tmdb_key, &self.cfg.fanart_key, &self.cfg.shoko_key, &self.cfg.sonarr_key, &self.cfg.radarr_key, &self.cfg.webhook_secret] {
            if k.len() > 3 {
                msg = msg.replace(k.trim(), "***");
                msg = msg.replace(&enc(k.trim()), "***");
            }
        }
        log_to_file(&format!("{} [{}] {}{}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"), kind, if ok { "" } else { "ERROR " }, msg));
        let _ = self.tx.send(Msg::Log(LogEntry { t: chrono::Local::now().format("%H:%M:%S").to_string(), kind, ok, msg }));
        (self.repaint)();
    }
    pub fn send(&self, m: Msg) {
        let _ = self.tx.send(m);
        (self.repaint)();
    }
}

pub fn enc(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            o.push(b as char)
        } else {
            o.push_str(&format!("%{:02X}", b))
        }
    }
    o
}

fn agent() -> &'static ureq::Agent {
    static A: OnceLock<ureq::Agent> = OnceLock::new();
    A.get_or_init(|| ureq::AgentBuilder::new().timeout(Duration::from_secs(30)).user_agent("clearlogo-fallback/0.2").build())
}

fn err_text(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(c, _) => format!("HTTP {c}"),
        e => e.to_string(),
    }
}

pub fn plex_get(env: &Env, path: &str) -> Result<Value, String> {
    let sep = if path.contains('?') { '&' } else { '?' };
    let url = format!("{}{}{}X-Plex-Token={}", env.cfg.plex_url.trim_end_matches('/'), path, sep, enc(&env.cfg.token));
    let t = Instant::now();
    let r = agent().get(&url).set("Accept", "application/json").call();
    let ms = t.elapsed().as_millis();
    match r {
        Ok(r) => {
            env.log("Plex", true, format!("GET {} > 200 ({ms} ms)", path.split('?').next().unwrap_or(path)));
            r.into_json::<Value>().map_err(|e| e.to_string())
        }
        Err(e) => {
            let t = err_text(e);
            env.log("Plex", false, format!("GET {} > {t}", path.split('?').next().unwrap_or(path)));
            Err(format!("Plex: {t}"))
        }
    }
}

/// One applied logo, kept so it can be listed and undone.
#[derive(Clone)]
pub struct Hist {
    pub t: String,
    pub id: String,
    pub url: String,
    pub prev: String,
    pub undone: bool,
}

fn hist_path() -> Option<std::path::PathBuf> {
    cfg_path().map(|p| p.with_file_name("history.json"))
}

pub fn history() -> &'static Mutex<Vec<Hist>> {
    static H: OnceLock<Mutex<Vec<Hist>>> = OnceLock::new();
    H.get_or_init(|| {
        let v: Vec<Value> = hist_path().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let g = |x: &Value, k: &str| x[k].as_str().unwrap_or("").to_string();
        Mutex::new(v.iter().map(|x| Hist { t: g(x, "t"), id: g(x, "id"), url: g(x, "url"), prev: g(x, "prev"), undone: x["undone"].as_bool().unwrap_or(false) }).collect())
    })
}

fn save_history(h: &[Hist]) {
    if let Some(p) = hist_path() {
        let v: Vec<Value> = h.iter().map(|x| json!({"t":x.t,"id":x.id,"url":x.url,"prev":x.prev,"undone":x.undone})).collect();
        write_private(&p, Value::Array(v).to_string().as_bytes());
    }
}

/// Key of the logo currently selected in Plex for this item ("" when none).
fn current_logo_key(env: &Env, id: &str) -> String {
    plex_get(env, &format!("/library/metadata/{id}/clearLogos"))
        .ok()
        .and_then(|v| v["MediaContainer"]["Metadata"].as_array().and_then(|a| a.iter().find(|x| x["selected"] == true).and_then(|x| x["key"].as_str().map(String::from))))
        .map(|k| unwrap_plex_key(&k))
        .unwrap_or_default()
}

fn pct_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut o = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() + 0 && i + 2 <= b.len() - 1 {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                o.push(v);
                i += 3;
                continue;
            }
        }
        o.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&o).to_string()
}

/// Plex lists local logos as `/library/metadata/ID/file?url=metadata%3A%2F%2F…`, but selecting one needs the inner `metadata://…` URL.
fn unwrap_plex_key(k: &str) -> String {
    match k.split_once("file?url=") {
        Some((_, inner)) => pct_decode(inner),
        None => k.to_string(),
    }
}

fn put_logo(env: &Env, id: &str, url: &str) -> Result<(), String> {
    let full = format!("{}/library/metadata/{}/clearLogo?url={}&X-Plex-Token={}", env.cfg.plex_url.trim_end_matches('/'), id, enc(url), enc(&env.cfg.token));
    match agent().put(&full).call() {
        Ok(_) => {
            env.log("Plex", true, format!("PUT /library/metadata/{id}/clearLogo > 200"));
            Ok(())
        }
        Err(e) => {
            let t = err_text(e);
            env.log("Plex", false, format!("PUT /library/metadata/{id}/clearLogo > {t}"));
            Err(t)
        }
    }
}

pub fn apply_logo(env: &Env, id: &str, url: &str) -> Result<(), String> {
    let prev = current_logo_key(env, id);
    put_logo(env, id, url)?;
    let mut h = history().lock().unwrap();
    h.push(Hist { t: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(), id: id.into(), url: url.into(), prev, undone: false });
    let n = h.len();
    if n > 1000 {
        h.drain(0..n - 1000);
    }
    save_history(&h);
    Ok(())
}

/// Puts back the logo that was selected before the last application for this title.
pub fn undo_logo(env: &Env, id: &str) -> Result<(), String> {
    let prev = {
        let h = history().lock().unwrap();
        let e = h.iter().rev().find(|e| e.id == id && !e.undone).ok_or("Nothing to undo for this title")?;
        if e.prev.is_empty() {
            return Err("No previous logo to go back to".into());
        }
        e.prev.clone()
    };
    put_logo(env, id, &prev)?;
    let mut h = history().lock().unwrap();
    if let Some(e) = h.iter_mut().rev().find(|e| e.id == id && !e.undone) {
        e.undone = true;
    }
    save_history(&h);
    Ok(())
}

// ---------- Notifications (Discord, ntfy, Telegram) ----------
pub fn notify(env: &Env, text: &str) -> Vec<String> {
    let c = &env.cfg;
    let mut errs = vec![];
    let mut run = |name: &str, r: Result<ureq::Response, ureq::Error>| {
        if let Err(e) = r {
            errs.push(format!("{name}: {}", err_text(e)));
        }
    };
    if !c.notify_discord.trim().is_empty() {
        run("Discord", agent().post(c.notify_discord.trim()).send_json(json!({"username":"ClearLogo Fallback","content":text})));
    }
    if !c.notify_ntfy.trim().is_empty() {
        run("ntfy", agent().post(c.notify_ntfy.trim()).set("Title", "ClearLogo Fallback").send_string(text));
    }
    if !c.notify_telegram_token.trim().is_empty() && !c.notify_telegram_chat.trim().is_empty() {
        run("Telegram", agent().post(&format!("https://api.telegram.org/bot{}/sendMessage", c.notify_telegram_token.trim())).send_json(json!({"chat_id":c.notify_telegram_chat.trim(),"text":text})));
    }
    for e in &errs {
        env.log("Info", false, format!("Notification failed — {e}"));
    }
    errs
}

pub fn notify_bg(env: &Env, text: String) {
    let env = env.clone();
    std::thread::spawn(move || {
        notify(&env, &text);
    });
}


pub fn list_libraries(env: &Env) {
    match plex_get(env, "/library/sections") {
        Ok(v) => {
            if !env.cfg.tmdb_key.trim().is_empty() {
                match tmdb_get(env, "/configuration") {
                    Ok(_) => env.log("TMDB", true, "TMDB key is valid"),
                    Err(e) => env.send(Msg::Fail(format!("{e} — check the TMDB key"))),
                }
            }
            let l = v["MediaContainer"]["Directory"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .iter()
                .filter(|d| matches!(d["type"].as_str(), Some("show") | Some("movie")))
                .map(|d| (d["key"].as_str().unwrap_or("").to_string(), d["title"].as_str().unwrap_or("").to_string()))
                .collect();
            env.send(Msg::Libraries(l));
        }
        Err(e) => env.send(Msg::Fail(e)),
    }
}

type Cache = std::collections::HashMap<String, (u64, Value)>;

fn cache() -> &'static Mutex<(Cache, usize)> {
    static C: OnceLock<Mutex<(Cache, usize)>> = OnceLock::new();
    C.get_or_init(|| {
        let m = cfg_path()
            .map(|p| p.with_file_name("tmdb-cache.json"))
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| serde_json::from_str::<std::collections::HashMap<String, (u64, Value)>>(&t).ok())
            .unwrap_or_default();
        Mutex::new((m, 0))
    })
}

/// Writes the local cache of TMDB responses to disk.
pub fn flush_cache() {
    if let Some(p) = cfg_path().map(|p| p.with_file_name("tmdb-cache.json")) {
        let mut g = cache().lock().unwrap();
        let now = now_s();
        g.0.retain(|_, (t, _)| now.saturating_sub(*t) < 30 * 86400);
        if let Ok(t) = serde_json::to_string(&g.0) {
            drop(g);
            write_private(&p, t.as_bytes());
        }
    }
}

pub fn tmdb_get(env: &Env, path: &str) -> Result<Value, String> {
    let ttl = env.cfg.cache_days as u64 * 86400;
    if ttl > 0 {
        let g = cache().lock().unwrap();
        if let Some((t, v)) = g.0.get(path) {
            if now_s().saturating_sub(*t) < ttl {
                let v = v.clone();
                drop(g);
                env.log("Cache", true, format!("GET {path} (already in the local cache, no TMDB call)"));
                return Ok(v);
            }
        }
    }
    let v = tmdb_fetch(env, path)?;
    if ttl > 0 {
        let mut g = cache().lock().unwrap();
        g.0.insert(path.to_string(), (now_s(), v.clone()));
        g.1 += 1;
        if g.1 % 50 == 0 {
            drop(g);
            flush_cache();
        }
    }
    Ok(v)
}

fn tmdb_fetch(env: &Env, path: &str) -> Result<Value, String> {
    let sep = if path.contains('?') { '&' } else { '?' };
    let key = env.cfg.tmdb_key.trim();
    let bearer = key.starts_with("eyJ");
    let url = if bearer { format!("https://api.themoviedb.org/3{path}") } else { format!("https://api.themoviedb.org/3{path}{sep}api_key={}", enc(key)) };
    for attempt in 0..2 {
        let t = Instant::now();
        let mut req = agent().get(&url);
        if bearer {
            req = req.set("Authorization", &format!("Bearer {key}"));
        }
        let r = req.call();
        let ms = t.elapsed().as_millis();
        match r {
            Ok(r) => {
                let v = r.into_json::<Value>().map_err(|e| e.to_string())?;
                env.log("TMDB", true, format!("GET {path} > 200 ({ms} ms)"));
                return Ok(v);
            }
            Err(ureq::Error::Status(429, _)) if attempt == 0 => {
                env.log("TMDB", false, format!("GET {path} > 429, retrying in 2 s"));
                std::thread::sleep(Duration::from_secs(2));
            }
            Err(e) => {
                let t = err_text(e);
                env.log("TMDB", false, format!("GET {path} > {t}"));
                if t == "HTTP 401" {
                    env.log("TMDB", false, "Key rejected: use the \"API Key\" (v3) or the \"API Read Access Token\" (v4) from themoviedb.org/settings/api");
                }
                return Err(format!("TMDB: {t}"));
            }
        }
    }
    Err("TMDB: too many requests".into())
}

/// (full url, preview url)
pub type Logo = (String, String);

#[derive(Default)]
pub struct Pick {
    pub by_lang: std::collections::HashMap<String, (f64, Logo)>,
    pub counts: std::collections::HashMap<String, usize>,
    pub neutral: Option<(f64, Logo)>,
    pub n_neutral: usize,
}

fn lang_label(code: &str) -> String {
    format!("{} ({code})", crate::LANG_NAMES.iter().find(|l| l.0 == code).map(|l| l.1).unwrap_or(code))
}

/// Picks the fallback logo according to the settings: fallback language, no language, original language.
pub fn choose(env: &Env, kind: &str, id: &str, p: &Pick, include_loc: bool) -> Option<(Logo, String)> {
    let c = &env.cfg;
    if include_loc {
        if let Some((_, l)) = p.by_lang.get(&c.lang) {
            return Some((l.clone(), format!("in {}", lang_label(&c.lang))));
        }
    }
    if let Some((_, l)) = p.by_lang.get(&c.fallback_lang) {
        return Some((l.clone(), format!("fallback {}", lang_label(&c.fallback_lang))));
    }
    if c.accept_neutral {
        if let Some((_, l)) = &p.neutral {
            return Some((l.clone(), "no language".into()));
        }
    }
    if c.original {
        if let Ok(v) = tmdb_get(env, &format!("/{kind}/{id}")) {
            if let Some(ol) = v["original_language"].as_str() {
                if let Some((_, l)) = p.by_lang.get(ol) {
                    return Some((l.clone(), format!("original language {}", lang_label(ol))));
                }
            }
        }
    }
    None
}

/// Best logo: well rated, wide, plausible proportions, preferably not SVG.
fn score(l: &Value) -> f64 {
    let w = l["width"].as_f64().unwrap_or(0.0);
    let h = l["height"].as_f64().unwrap_or(1.0).max(1.0);
    let ratio = w / h;
    let mut s = l["vote_average"].as_f64().unwrap_or(0.0) * 100.0 + w.min(2000.0) / 40.0 + l["vote_count"].as_f64().unwrap_or(0.0).min(10.0);
    if ratio < 1.2 || ratio > 9.0 {
        s -= 40.0;
    }
    if w < 400.0 {
        s -= 30.0;
    }
    if l["file_path"].as_str().map_or(false, |p| p.ends_with(".svg")) {
        s -= 5.0;
    }
    s
}

pub fn tmdb_logos(env: &Env, kind: &str, id: &str) -> Result<Pick, String> {
    let mut langs: Vec<&str> = crate::LANG_NAMES.iter().map(|l| l.0).collect();
    for c in [env.cfg.lang.as_str(), env.cfg.fallback_lang.as_str()] {
        if !langs.contains(&c) {
            langs.push(c);
        }
    }
    langs.push("null");
    let v = tmdb_get(env, &format!("/{kind}/{id}/images?include_image_language={}", langs.join(",")))?;
    let mut p = Pick::default();
    for l in v["logos"].as_array().cloned().unwrap_or_default() {
        let Some(path) = l["file_path"].as_str() else { continue };
        let logo = (
            format!("https://image.tmdb.org/t/p/original{path}"),
            if path.ends_with(".svg") { String::new() } else { format!("https://image.tmdb.org/t/p/w300{path}") },
        );
        let s = score(&l);
        match l["iso_639_1"].as_str() {
            Some(c) => {
                *p.counts.entry(c.to_string()).or_default() += 1;
                if p.by_lang.get(c).map_or(true, |(b, _)| s > *b) {
                    p.by_lang.insert(c.to_string(), (s, logo));
                }
            }
            None => {
                p.n_neutral += 1;
                if p.neutral.as_ref().map_or(true, |(b, _)| s > *b) {
                    p.neutral = Some((s, logo));
                }
            }
        }
    }
    Ok(p)
}

// ---------- Anime ----------
fn throttle(ms: u64) {
    static L: OnceLock<Mutex<Instant>> = OnceLock::new();
    let m = L.get_or_init(|| Mutex::new(Instant::now() - Duration::from_secs(5)));
    let mut g = m.lock().unwrap();
    let el = g.elapsed();
    if el < Duration::from_millis(ms) {
        std::thread::sleep(Duration::from_millis(ms) - el);
    }
    *g = Instant::now();
}

fn anilist(env: &Env, title: &str, year: Option<i64>) -> Option<Vec<String>> {
    throttle(2200);
    let body = json!({"query":"query($s:String){Page(perPage:6){media(search:$s,type:ANIME,sort:SEARCH_MATCH){id idMal title{romaji english} synonyms startDate{year} format isAdult}}}","variables":{"s":title}});
    let t = Instant::now();
    let mut res = agent().post("https://graphql.anilist.co").send_json(body.clone());
    if let Err(ureq::Error::Status(429, r)) = &res {
        let w: u64 = r.header("Retry-After").and_then(|x| x.parse().ok()).unwrap_or(30).min(90);
        env.log("AniList", false, format!("Rate limit hit (429), pausing for {w} s"));
        std::thread::sleep(Duration::from_secs(w));
        res = agent().post("https://graphql.anilist.co").send_json(body);
    }
    match res {
        Ok(r) => {
            let v: Value = r.into_json().ok()?;
            let list = v["data"]["Page"]["media"].as_array().cloned().unwrap_or_default();
            let m = &list.iter().find(|m| match (m["startDate"]["year"].as_i64(), year) { (Some(a), Some(b)) => (a - b).abs() <= 1, _ => true }).cloned().unwrap_or(Value::Null);
            if m.is_null() && !list.is_empty() {
                env.log("AniList", true, format!("\"{title}\": results discarded (different years)"));
                return None;
            }
            if m.is_null() {
                env.log("AniList", true, format!("\"{title}\": no result ({} ms)", t.elapsed().as_millis()));
                return None;
            }
            let y = m["startDate"]["year"].as_i64();
            if let (Some(a), Some(b)) = (y, year) {
                if (a - b).abs() > 1 {
                    env.log("AniList", true, format!("\"{title}\": result discarded (year {a} ≠ {b})"));
                    return None;
                }
            }
            let mut t: Vec<String> = vec![];
            for k in ["english", "romaji"] {
                if let Some(s) = m["title"][k].as_str() {
                    if !t.iter().any(|x| x == s) {
                        t.push(s.to_string())
                    }
                }
            }
            env.log("AniList", true, format!("\"{title}\" > AniList #{} · {}", m["id"], t.join(" / ")));
            Some(t)
        }
        Err(e) => {
            env.log("AniList", false, format!("\"{title}\" > {}", err_text(e)));
            None
        }
    }
}

fn fanart(env: &Env, is_movie: bool, tvdb: Option<&str>, tmdb: Option<&str>) -> Option<Logo> {
    let (path, keys): (String, [&str; 2]) = if is_movie {
        (format!("movies/{}", tmdb?), ["hdmovielogo", "movielogo"])
    } else {
        (format!("tv/{}", tvdb?), ["hdtvlogo", "clearlogo"])
    };
    let url = format!("https://webservice.fanart.tv/v3/{path}?api_key={}", enc(&env.cfg.fanart_key));
    let t = Instant::now();
    match agent().get(&url).call() {
        Ok(r) => {
            let v: Value = r.into_json().ok()?;
            env.log("Fanart", true, format!("GET /v3/{path} > 200 ({} ms)", t.elapsed().as_millis()));
            let mut all: Vec<Value> = vec![];
            for k in keys {
                all.extend(v[k].as_array().cloned().unwrap_or_default());
            }
            let pick = |lang: &str| {
                all.iter()
                    .filter(|x| x["lang"].as_str().unwrap_or("") == lang)
                    .max_by_key(|x| x["likes"].as_str().and_then(|s| s.parse::<i64>().ok()).unwrap_or(0))
                    .and_then(|x| x["url"].as_str().map(String::from))
            };
            let u = pick(&env.cfg.lang).or_else(|| pick(&env.cfg.fallback_lang)).or_else(|| if env.cfg.accept_neutral { pick("00").or_else(|| pick("")) } else { None })?;
            let prev = u.replace("/fanart/", "/preview/");
            Some((u, prev))
        }
        Err(e) => {
            env.log("Fanart", false, format!("GET /v3/{path} > {}", err_text(e)));
            None
        }
    }
}

fn shoko_tmdb(env: &Env, title: &str) -> Option<String> {
    let url = format!("{}/api/v3/Series/Search?query={}&fuzzy=true&limit=1", env.cfg.shoko_url.trim_end_matches('/'), enc(title));
    match agent().get(&url).set("apikey", &env.cfg.shoko_key).call() {
        Ok(r) => {
            let v: Value = r.into_json().ok()?;
            let first = v.as_array().and_then(|a| a.first()).or_else(|| v["List"].as_array().and_then(|a| a.first()))?;
            let name = first["Name"].as_str().unwrap_or("?").to_string();
            let tm = first["IDs"]["TMDB"]["Show"].as_array().and_then(|a| a.first()).map(|x| x.to_string().trim_matches('"').to_string());
            env.log("Shoko", true, format!("\"{title}\" > {name} · AniDB {} · TMDB {}", first["IDs"]["AniDB"], tm.clone().unwrap_or("—".into())));
            tm
        }
        Err(e) => {
            env.log("Shoko", false, format!("Search \"{title}\" > {}", err_text(e)));
            None
        }
    }
}

fn year_of(v: &Value) -> Option<i64> {
    v["first_air_date"].as_str().or(v["release_date"].as_str()).and_then(|d| d.get(0..4)).and_then(|y| y.parse().ok())
}

fn anime_fallback(env: &Env, title: &str, year: Option<i64>, is_movie: bool, tvdb: Option<&str>, tmdb: Option<&str>) -> Option<(Logo, String)> {
    let kind = if is_movie { "movie" } else { "tv" };
    let al = anilist(env, title, year);
    if let Some(tid) = (!env.cfg.shoko_url.is_empty()).then(|| shoko_tmdb(env, title)).flatten() {
        if Some(tid.as_str()) != tmdb {
            if let Ok(p) = tmdb_logos(env, kind, &tid) {
                if let Some((l, _)) = choose(env, kind, &tid, &p, true) {
                    return Some((l, "Shoko > TMDB".into()));
                }
            }
        }
    }
    if !env.cfg.fanart_key.is_empty() {
        if let Some(l) = fanart(env, is_movie, tvdb, tmdb) {
            return Some((l, "Fanart.tv".into()));
        }
    }
    for t in al.unwrap_or_default() {
        let v = match tmdb_get(env, &format!("/search/{kind}?query={}&language=en-US&include_adult=true", enc(&t))) {
            Ok(v) => v,
            Err(e) if e.contains("401") => return None,
            Err(_) => continue,
        };
        for r in v["results"].as_array().cloned().unwrap_or_default().iter().take(3) {
            let id = r["id"].to_string();
            if Some(id.as_str()) == tmdb {
                continue;
            }
            if let (Some(a), Some(b)) = (year_of(r), year) {
                if (a - b).abs() > 1 {
                    continue;
                }
            }
            if let Ok(p) = tmdb_logos(env, kind, &id) {
                if let Some((l, _)) = choose(env, kind, &id, &p, true) {
                    return Some((l, format!("AniList > TMDB #{id}")));
                }
            }
        }
    }
    None
}

// ---------- Sonarr / Radarr ----------
pub struct Servarr {
    pub tmdb: Option<String>,
    pub logo: Option<Logo>,
}

fn svc(env: &Env, radarr: bool) -> (&str, &str, &'static str) {
    if radarr { (env.cfg.radarr_url.trim_end_matches('/'), env.cfg.radarr_key.trim(), "Radarr") } else { (env.cfg.sonarr_url.trim_end_matches('/'), env.cfg.sonarr_key.trim(), "Sonarr") }
}

/// Queries Sonarr/Radarr: their images (clearlogo) are already cached there, and they know the TMDB id.
pub fn servarr_lookup(env: &Env, is_movie: bool, tvdb: Option<&str>, tmdb: Option<&str>, title: &str) -> Option<Servarr> {
    let (base, key, name) = svc(env, is_movie);
    if base.is_empty() || key.is_empty() {
        return None;
    }
    let path = if is_movie { format!("/api/v3/movie?tmdbId={}", tmdb?) } else { format!("/api/v3/series?tvdbId={}", tvdb?) };
    let t = Instant::now();
    match agent().get(&format!("{base}{path}")).set("X-Api-Key", key).call() {
        Ok(r) => {
            let v: Value = r.into_json().ok()?;
            let Some(first) = v.as_array().and_then(|a| a.first()) else {
                env.log(name, true, format!("{title}: not in {name} ({} ms)", t.elapsed().as_millis()));
                return None;
            };
            let tm = first["tmdbId"].as_i64().filter(|x| *x > 0).map(|x| x.to_string());
            let logo = first["images"].as_array().and_then(|a| a.iter().find(|x| x["coverType"] == "clearlogo")).and_then(|x| {
                let remote = x["remoteUrl"].as_str().filter(|u| !u.is_empty());
                match remote {
                    Some(u) => Some((u.to_string(), if u.ends_with(".svg") { String::new() } else { u.to_string() })),
                    None => x["url"].as_str().map(|u| (format!("{base}{u}{}apikey={key}", if u.contains('?') { '&' } else { '?' }), String::new())),
                }
            });
            env.log(name, true, format!("{title}: found in {name} · cached logo: {} ({} ms)", if logo.is_some() { "yes" } else { "no" }, t.elapsed().as_millis()));
            Some(Servarr { tmdb: tm, logo })
        }
        Err(e) => {
            env.log(name, false, format!("{title}: {}", err_text(e)));
            None
        }
    }
}

/// Tests the connection to a service; returns (ok, message).
pub fn test_service(env: &Env, which: &str) -> (bool, String) {
    let c = &env.cfg;
    let r: Result<String, String> = match which {
        "plex" => plex_get(env, "/identity").map(|v| format!("Connected · version {}", v["MediaContainer"]["version"].as_str().unwrap_or("?"))),
        "tmdb" => tmdb_fetch(env, "/configuration").map(|_| "Key is valid".to_string()),
        "shoko" => agent().get(&format!("{}/api/v3/Series?pageSize=1&page=1", c.shoko_url.trim_end_matches('/'))).set("apikey", &c.shoko_key).call().map(|_| "Connected".to_string()).map_err(err_text),
        "sonarr" | "radarr" => {
            let (b, k, n) = svc(env, which == "radarr");
            agent().get(&format!("{b}/api/v3/system/status")).set("X-Api-Key", k).call().map_err(err_text).and_then(|r| r.into_json::<Value>().map_err(|e| e.to_string())).map(|v| format!("{n} {}", v["version"].as_str().unwrap_or("")))
        }
        "fanart" => agent().get(&format!("https://webservice.fanart.tv/v3/tv/121361?api_key={}", enc(c.fanart_key.trim()))).call().map(|_| "Key is valid".to_string()).map_err(err_text),
        "anilist" => agent().post("https://graphql.anilist.co").send_json(json!({"query":"{ Media(id:1){id} }"})).map(|_| "Reachable".to_string()).map_err(err_text),
        _ => Err("unknown".into()),
    };
    match r {
        Ok(m) => (true, m),
        Err(e) => (false, e),
    }
}

/// Creates a webhook in Sonarr/Radarr that notifies this application on every import.
pub fn register_webhook(env: &Env, radarr: bool) -> Result<String, String> {
    let (b, k, n) = svc(env, radarr);
    let mut url = env.cfg.public_url.trim().to_string();
    if !env.cfg.webhook_secret.is_empty() {
        url = format!("{url}{}key={}", if url.contains('?') { '&' } else { '?' }, enc(&env.cfg.webhook_secret));
    }
    if b.is_empty() || k.is_empty() || url.is_empty() {
        return Err("Fill in the service address and key, as well as this application's address".into());
    }
    let existing: Value = agent().get(&format!("{b}/api/v3/notification")).set("X-Api-Key", k).call().map_err(err_text)?.into_json().map_err(|e| e.to_string())?;
    if existing.as_array().map_or(false, |a| a.iter().any(|x| x["name"] == "ClearLogo Fallback")) {
        return Ok("Webhook already exists".into());
    }
    let mut body = json!({"name":"ClearLogo Fallback","implementation":"Webhook","implementationName":"Webhook","configContract":"WebhookSettings",
        "onGrab":false,"onDownload":true,"onUpgrade":true,"onRename":true,"tags":[],
        "fields":[{"name":"url","value":url},{"name":"method","value":1},{"name":"username","value":""},{"name":"password","value":""}]});
    body[if radarr { "onMovieAdded" } else { "onSeriesAdd" }] = json!(true);
    agent().post(&format!("{b}/api/v3/notification")).set("X-Api-Key", k).send_json(body).map_err(err_text)?;
    env.log(n, true, format!("Webhook created in {n}"));
    Ok("Webhook created".into())
}

// ---------- Analysing one title ----------
/// Ids of titles whose fallback logo the user chose to ignore (persisted in `ignored.json`).
pub fn ignored() -> &'static Mutex<HashSet<String>> {
    static I: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    I.get_or_init(|| {
        let s = cfg_path()
            .map(|p| p.with_file_name("ignored.json"))
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| serde_json::from_str::<Vec<String>>(&t).ok())
            .unwrap_or_default();
        Mutex::new(s.into_iter().collect())
    })
}

/// Adds (`on`) or removes titles from the ignore list and saves it.
pub fn set_ignored(ids: &[String], on: bool) {
    let mut g = ignored().lock().unwrap();
    for id in ids {
        if on { g.insert(id.clone()); } else { g.remove(id); }
    }
    if let Some(p) = cfg_path().map(|p| p.with_file_name("ignored.json")) {
        let mut v: Vec<&String> = g.iter().collect();
        v.sort();
        if let Ok(t) = serde_json::to_string(&v) {
            write_private(&p, t.as_bytes());
        }
    }
}

pub fn analyse(env: &Env, m: &Value) -> Item {
    let mut it = analyse_inner(env, m);
    if it.status == Status::Fallback && ignored().lock().unwrap().contains(&it.id) {
        it.status = Status::Ignored;
        it.note = "Ignored by you".into();
    }
    it
}

fn analyse_inner(env: &Env, m: &Value) -> Item {
    let cfg = &env.cfg;
    let title = m["title"].as_str().unwrap_or("?").to_string();
    let year = m["year"].as_i64();
    let mut it = Item {
        id: m["ratingKey"].as_str().map(String::from).unwrap_or_else(|| m["ratingKey"].to_string()),
        title: title.clone(),
        year: year.map(|y| y.to_string()).unwrap_or_default(),
        status: Status::NoneAnywhere,
        full_url: String::new(),
        preview: String::new(),
        source: String::new(),
        anime: false,
        note: String::new(),
        lib: String::new(),
        added: m["addedAt"].as_u64().unwrap_or(0),
        cur: m["Image"].as_array().and_then(|a| a.iter().find(|x| x["type"] == "clearLogo")).and_then(|x| x["url"].as_str()).unwrap_or("").to_string(),
    };
    let has = m["Image"].as_array().map_or(false, |a| a.iter().any(|x| x["type"] == "clearLogo"));
    if has && !cfg.force {
        it.status = Status::HasLogo;
        it.note = "Logo already in Plex".into();
        return it;
    }
    let guid = |p: &str| m["Guid"].as_array().and_then(|g| g.iter().find_map(|x| x["id"].as_str().and_then(|s| s.strip_prefix(p)).map(String::from)));
    let (mut tmdb, tvdb) = (guid("tmdb://"), guid("tvdb://"));
    let is_movie = m["type"] == "movie";
    let kind = if is_movie { "movie" } else { "tv" };
    // 1) Sonarr / Radarr: images already cached there, before any external call
    let sv = servarr_lookup(env, is_movie, tvdb.as_deref(), tmdb.as_deref(), &title);
    if tmdb.is_none() {
        tmdb = sv.as_ref().and_then(|x| x.tmdb.clone());
    }
    let cached = if cfg.servarr_cache && cfg.fallback_lang == "en" { sv.as_ref().and_then(|x| x.logo.clone()) } else { None };
    if tmdb.is_none() {
        let ext = tvdb.as_ref().map(|t| (t.clone(), "tvdb_id")).or(guid("imdb://").map(|t| (t, "imdb_id")));
        if let Some((eid, src)) = ext {
            if let Ok(v) = tmdb_get(env, &format!("/find/{eid}?external_source={src}")) {
                let key = if is_movie { "movie_results" } else { "tv_results" };
                tmdb = v[key].as_array().and_then(|a| a.first()).map(|x| x["id"].to_string());
            }
        }
    }
    if let Some(id) = &tmdb {
        match tmdb_logos(env, kind, id) {
            Ok(p) => {
                env.log("Title", true, format!("{title}: {} {} · {} {} · {} no language", p.counts.get(&cfg.lang).unwrap_or(&0), cfg.lang, p.counts.get(&cfg.fallback_lang).unwrap_or(&0), cfg.fallback_lang, p.n_neutral));
                let prefer = cfg.prefer_fallback && cfg.lang != cfg.fallback_lang && p.by_lang.contains_key(&cfg.fallback_lang);
                if p.by_lang.contains_key(&cfg.lang) && !prefer {
                    if cfg.apply_localized {
                        if let Some((_, (full, prev))) = p.by_lang.get(&cfg.lang).cloned() {
                            it.status = Status::Fallback;
                            it.full_url = full;
                            it.preview = prev;
                            it.source = "TMDB".into();
                            it.note = format!("A \"{}\" logo exists on TMDB and Plex did not take it — ready to apply", cfg.lang);
                            return it;
                        }
                    }
                    it.status = Status::Localized;
                    it.note = format!("A \"{}\" logo exists on TMDB, but Plex did not take it", cfg.lang);
                    return it;
                }
                if let Some((full, prev)) = cached.clone() {
                    it.status = Status::Fallback;
                    it.full_url = full;
                    it.preview = prev;
                    it.source = if is_movie { "Radarr (cache)" } else { "Sonarr (cache)" }.into();
                    it.note = format!("No \"{}\" logo — English logo already cached in {}", cfg.lang, if is_movie { "Radarr" } else { "Sonarr" });
                    return it;
                }
                if let Some(((full, prev), what)) = choose(env, kind, id, &p, false) {
                    it.status = Status::Fallback;
                    it.full_url = full;
                    it.preview = prev;
                    it.source = "TMDB".into();
                    it.note = format!("No \"{}\" logo — {what} logo available", cfg.lang);
                    return it;
                }
            }
            Err(e) => {
                it.status = Status::Error;
                it.note = e;
                return it;
            }
        }
    } else if let Some((full, prev)) = cached.clone() {
        it.status = Status::Fallback;
        it.full_url = full;
        it.preview = prev;
        it.source = if is_movie { "Radarr (cache)" } else { "Sonarr (cache)" }.into();
        it.note = "English logo already cached in Sonarr/Radarr".into();
        return it;
    } else if !cfg.anime {
        it.status = Status::Error;
        it.note = "No TMDB id (check the library agent)".into();
        return it;
    }
    if cfg.anime {
        if let Some(((full, prev), src)) = anime_fallback(env, &title, year, is_movie, tvdb.as_deref(), tmdb.as_deref()) {
            it.status = Status::Fallback;
            it.full_url = full;
            it.preview = prev;
            it.anime = true;
            it.note = format!("Logo found via {src}");
            it.source = src;
            return it;
        }
    }
    it.note = if cfg.anime { "No logo found anywhere".into() } else { "No logo on TMDB (enable the anime option for anime)".into() };
    it
}

// ---------- Analysing a library (several threads) ----------
pub fn scan(env: Env, lib: String, cancel: Arc<AtomicBool>) {
    let v = match plex_get(&env, &format!("/library/sections/{lib}/all?includeGuids=1")) {
        Ok(v) => v,
        Err(e) => {
            env.send(Msg::Fail(e));
            return;
        }
    };
    let metas = Arc::new(v["MediaContainer"]["Metadata"].as_array().cloned().unwrap_or_default());
    let n = metas.len();
    env.send(Msg::ScanStart(n));
    let next = Arc::new(AtomicUsize::new(0));
    let done = Arc::new(AtomicUsize::new(0));
    let mut hs = vec![];
    for _ in 0..6 {
        let (env, metas, next, done, cancel, lib) = (env.clone(), metas.clone(), next.clone(), done.clone(), cancel.clone(), lib.clone());
        hs.push(std::thread::spawn(move || loop {
            let i = next.fetch_add(1, Ordering::SeqCst);
            if i >= metas.len() || cancel.load(Ordering::SeqCst) {
                break;
            }
            let mut it = analyse(&env, &metas[i]);
            it.lib = lib.clone();
            if it.status == Status::Error && it.note.contains("401") {
                cancel.store(true, Ordering::SeqCst);
            }
            let d = done.fetch_add(1, Ordering::SeqCst) + 1;
            env.send(Msg::Progress(d, metas.len(), it.title.clone()));
            env.send(Msg::Item(it));
        }));
    }
    for h in hs {
        let _ = h.join();
    }
    flush_cache();
    env.log("Info", true, if cancel.load(Ordering::SeqCst) { "Analysis interrupted".to_string() } else { format!("Analysis finished: {n} titles") });
    env.send(Msg::ScanDone);
}

pub fn apply_many(env: Env, jobs: Vec<(String, String)>) {
    let (mut ok, mut ko) = (0, 0);
    for (id, url) in jobs {
        let m = match apply_logo(&env, &id, &url) {
            Ok(_) => {
                ok += 1;
                Msg::Applied(id, Status::Done, "Logo applied in Plex".into())
            }
            Err(e) => {
                ko += 1;
                Msg::Applied(id, Status::Error, format!("Failed: {e}"))
            }
        };
        env.send(m);
    }
    if env.cfg.notify_applied && ok + ko > 0 {
        notify_bg(&env, format!("ClearLogo Fallback: {ok} logo(s) applied in Plex{}", if ko > 0 { format!(", {ko} failed") } else { String::new() }));
    }
    env.send(Msg::Idle);
}

// ---------- Monitoring (Plex polling + Sonarr/Radarr webhook) ----------
fn now_s() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// If a secret is set, it must appear in the URL (`?key=…`) or in the `X-Webhook-Secret` header.
fn webhook_authorized(secret: &str, buf: &[u8], body_at: Option<usize>) -> bool {
    let secret = secret.trim();
    if secret.is_empty() {
        return true;
    }
    let head = String::from_utf8_lossy(&buf[..body_at.unwrap_or(buf.len())]).to_string();
    let first = head.lines().next().unwrap_or("");
    let target = first.split_whitespace().nth(1).unwrap_or("");
    let q = target.split_once('?').map(|x| x.1).unwrap_or("");
    let by_query = q.split('&').any(|kv| kv.strip_prefix("key=").map_or(false, |v| v == enc(secret)));
    let by_header = head.lines().any(|l| l.to_lowercase().starts_with("x-webhook-secret:") && l.splitn(2, ':').nth(1).map_or(false, |v| v.trim() == secret));
    by_query || by_header
}

fn webhook(env: Env, stop: Arc<AtomicBool>, kick: Arc<AtomicU64>) {
    let l = match std::net::TcpListener::bind(("0.0.0.0", env.cfg.port)) {
        Ok(l) => l,
        Err(e) => {
            env.log("Webhook", false, format!("Cannot bind port {}: {e}", env.cfg.port));
            return;
        }
    };
    let _ = l.set_nonblocking(true);
    env.log("Webhook", true, format!("Listening on port {}", env.cfg.port));
    while !stop.load(Ordering::SeqCst) {
        match l.accept() {
            Ok((mut s, a)) => {
                let _ = s.set_nonblocking(false);
                let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
                let mut buf = Vec::new();
                let mut tmp = [0u8; 4096];
                let mut body_at = None;
                loop {
                    match s.read(&mut tmp) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => buf.extend_from_slice(&tmp[..n]),
                    }
                    if buf.len() > 1_000_000 {
                        break;
                    }
                    if body_at.is_none() {
                        body_at = buf.windows(4).position(|w| w == b"\r\n\r\n").map(|p| p + 4);
                    }
                    if let Some(b) = body_at {
                        let head = String::from_utf8_lossy(&buf[..b]).to_lowercase();
                        let cl = head.lines().find_map(|l| l.strip_prefix("content-length:").and_then(|x| x.trim().parse::<usize>().ok())).unwrap_or(0);
                        if buf.len() >= b + cl {
                            break;
                        }
                    }
                }
                if !webhook_authorized(&env.cfg.webhook_secret, &buf, body_at) {
                    let _ = s.write_all(b"HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                    env.log("Webhook", false, format!("Request from {} refused (missing or wrong secret)", a.ip()));
                    continue;
                }
                let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nOK");
                let body = body_at.map(|b| String::from_utf8_lossy(&buf[b..]).to_string()).unwrap_or_default();
                let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
                let ev = v["eventType"].as_str().unwrap_or("?").to_string();
                let name = v["series"]["title"].as_str().or(v["movie"]["title"].as_str()).or(v["movie"]["name"].as_str()).unwrap_or("").to_string();
                let app = if v.get("series").is_some() { "Sonarr" } else if v.get("movie").is_some() { "Radarr" } else { "?" };
                env.log("Webhook", true, format!("{app} ({}): {ev} {name}", a.ip()));
                if body.contains("library.new") {
                    env.log("Webhook", true, format!("Plex ({}): library.new", a.ip()));
                    kick.store(now_s() + env.cfg.delay_s as u64, Ordering::SeqCst);
                    env.log("Monitoring", true, format!("Analysis scheduled in {} s", env.cfg.delay_s));
                } else if matches!(ev.as_str(), "Download" | "SeriesAdd" | "MovieAdded" | "Rename" | "MovieFileImported" | "EpisodeFileImported") {
                    kick.store(now_s() + env.cfg.delay_s as u64, Ordering::SeqCst);
                    env.log("Monitoring", true, format!("Analysis scheduled in {} s", env.cfg.delay_s));
                }
            }
            Err(_) => std::thread::sleep(Duration::from_millis(250)),
        }
    }
}

fn poll(env: &Env, libs: &[String], seen: &mut HashSet<String>, first: bool) {
    const PAGE: usize = 100;
    const MAX_PAGES: usize = 5;
    for lib in libs {
      for page in 0..MAX_PAGES {
        let Ok(v) = plex_get(env, &format!("/library/sections/{lib}/all?includeGuids=1&sort=addedAt:desc&X-Plex-Container-Start={}&X-Plex-Container-Size={PAGE}", page * PAGE)) else { break };
        let metas = v["MediaContainer"]["Metadata"].as_array().cloned().unwrap_or_default();
        let all_seen = !first && !metas.is_empty() && metas.iter().all(|m| m["ratingKey"].as_str().map_or(true, |id| seen.contains(id)));
        let n = metas.len();
        for m in metas {
            let id = m["ratingKey"].as_str().unwrap_or("").to_string();
            if id.is_empty() || seen.contains(&id) {
                continue;
            }
            if first {
                seen.insert(id);
                continue;
            }
            env.log("Monitoring", true, format!("New title detected: {}", m["title"].as_str().unwrap_or("?")));
            let mut it = analyse(env, &m);
            it.lib = lib.clone();
            if it.status != Status::Error {
                seen.insert(id.clone());
            }
            if it.status == Status::Fallback && env.cfg.auto_apply {
                match apply_logo(env, &it.id, &it.full_url) {
                    Ok(_) => {
                        it.status = Status::Done;
                        it.note = format!("Applied automatically ({})", it.source);
                    }
                    Err(e) => {
                        it.status = Status::Error;
                        it.note = format!("Failed: {e}")
                    }
                }
                env.send(Msg::Applied(it.id.clone(), it.status, it.note.clone()));
                if it.status == Status::Done && env.cfg.notify_applied {
                    notify_bg(env, format!("✅ {} — logo applied ({})", it.title, it.source));
                }
            }
            if it.status == Status::NoneAnywhere && env.cfg.notify_missing {
                notify_bg(env, format!("⚠️ {} — no logo found anywhere", it.title));
            }
            env.send(Msg::Monitor(chrono::Local::now().format("%H:%M:%S").to_string(), it));
        }
        if n < PAGE || all_seen {
            break;
        }
      }
    }
    flush_cache();
}

pub fn monitor(env: Env, libs: Vec<String>, stop: Arc<AtomicBool>, kick: Arc<AtomicU64>) {
    {
        let (e, s, k) = (env.clone(), stop.clone(), kick.clone());
        std::thread::spawn(move || webhook(e, s, k));
    }
    let mut seen = HashSet::new();
    let mut first = true;
    let mut last = Instant::now();
    let every = Duration::from_secs(env.cfg.interval_min.max(1) as u64 * 60);
    poll(&env, &libs, &mut seen, true);
    env.log("Monitoring", true, format!("{} recent titles remembered; checking every {} min", seen.len(), env.cfg.interval_min));
    env.send(Msg::MonState(format!("Active — {} known titles", seen.len())));
    first = !first;
    while !stop.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(500));
        let k = kick.load(Ordering::SeqCst);
        let kicked = k != 0 && now_s() >= k;
        if kicked || last.elapsed() >= every {
            if kicked {
                kick.store(0, Ordering::SeqCst);
            }
            last = Instant::now();
            poll(&env, &libs, &mut seen, first);
            env.send(Msg::MonState(format!("Active — last check {}", chrono::Local::now().format("%H:%M:%S"))));
        }
    }
    flush_cache();
    env.log("Monitoring", true, "Monitoring stopped");
    env.send(Msg::MonState("Stopped".into()));
}

#[cfg(test)]
mod tests {
    use super::*;
    fn req(line: &str, hdr: &str) -> (Vec<u8>, Option<usize>) {
        let b = format!("{line}\r\nHost: x\r\n{hdr}\r\n").into_bytes();
        let n = b.len();
        (b, Some(n))
    }
    #[test]
    fn webhook_secret() {
        let (b, n) = req("POST /?key=abc%21 HTTP/1.1", "");
        assert!(webhook_authorized("abc!", &b, n));
        assert!(!webhook_authorized("other", &b, n));
        let (b, n) = req("POST / HTTP/1.1", "X-Webhook-Secret: s3\r\n");
        assert!(webhook_authorized("s3", &b, n));
        assert!(!webhook_authorized("s4", &b, n));
        assert!(webhook_authorized("", &b, n));
    }
}
