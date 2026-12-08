//! Browser GUI: a small HTTP server exposing a JSON API and the single-page interface in `web/index.html`.
use crate::api::*;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::Read;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;
use tiny_http::{Header, Method, Request, Response, Server};

/// Shown instead of a secret; sending it back unchanged keeps the stored value.
const MASK: &str = "••••••••";
const INDEX: &str = include_str!("web/index.html");

pub struct State {
    pub libs: Vec<(String, String)>,
    pub items: Vec<Item>,
    pub items_rev: u64,
    pub scanning: bool,
    pub auto_scan: bool,
    pub progress: (usize, usize, String),
    pub logs: VecDeque<(u64, LogEntry)>,
    pub log_seq: u64,
    pub tmdb_calls: usize,
    pub cache_hits: usize,
    pub log_errors: usize,
    pub busy: bool,
    pub message: String,
    pub message_ok: bool,
    pub mon_state: String,
    pub mon_on: bool,
    pub mon_items: Vec<(String, Item)>,
    pub tests: HashMap<String, (Option<bool>, String)>,
    pub applying: HashSet<String>,
    pub cancel: Arc<AtomicBool>,
}

#[derive(Clone)]
struct Engine {
    stop: Arc<AtomicBool>,
    cancel: Arc<AtomicBool>,
}

pub struct Shared {
    pub cfg: RwLock<Cfg>,
    tx: Sender<Msg>,
    pub st: Mutex<State>,
    engine: Mutex<Option<Engine>>,
    restart_lock: Mutex<()>,
    /// Pre-computed `Basic …` header value when WEB_PASSWORD is set.
    auth: RwLock<Option<String>>,
}

fn status_str(s: Status) -> &'static str {
    match s {
        Status::HasLogo => "ok",
        Status::Fallback => "fix",
        Status::Localized => "available",
        Status::NoneAnywhere => "none",
        Status::Done => "applied",
        Status::Error => "error",
        Status::Ignored => "ignored",
    }
}

fn item_json(i: &Item) -> Value {
    json!({"id":i.id,"title":i.title,"year":i.year,"status":status_str(i.status),"preview":i.preview,"source":i.source,
        "anime":i.anime,"note":i.note,"lib":i.lib,"added":i.added,"has_cur":!i.cur.is_empty(),"can_apply":i.status==Status::Fallback && !i.full_url.is_empty()})
}

fn b64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::new();
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        o.push(T[(n >> 18) as usize & 63] as char);
        o.push(T[(n >> 12) as usize & 63] as char);
        o.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        o.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    o
}

const STR_FIELDS: &[&str] = &[
    "plex_url", "token", "tmdb_key", "lang", "fallback_lang", "fanart_key", "shoko_url", "shoko_key", "sonarr_url", "sonarr_key", "radarr_url",
    "radarr_key", "public_url", "webhook_secret", "ui_lang", "libraries", "notify_discord", "notify_ntfy", "notify_telegram_token", "notify_telegram_chat",
];
const SECRET_FIELDS: &[&str] = &["token", "tmdb_key", "fanart_key", "shoko_key", "sonarr_key", "radarr_key", "webhook_secret", "web_password", "notify_discord", "notify_ntfy", "notify_telegram_token"];
const BOOL_FIELDS: &[&str] = &["original", "accept_neutral", "force", "anime", "auto_apply", "servarr_cache", "prefer_fallback", "apply_localized", "scan_on_start", "notify_applied", "notify_missing"];
const NUM_FIELDS: &[(&str, u64, u64)] = &[
    ("interval_min", 1, 1440),
    ("port", 1, 65535),
    ("delay_s", 0, 900),
    ("cache_days", 0, 90),
    ("scan_every_h", 0, 720),
    ("web_port", 1, 65535),
];

fn cfg_json(c: &Cfg) -> Value {
    json!({"plex_url":c.plex_url,"token":c.token,"tmdb_key":c.tmdb_key,"lang":c.lang,"fallback_lang":c.fallback_lang,"fanart_key":c.fanart_key,
        "shoko_url":c.shoko_url,"shoko_key":c.shoko_key,"sonarr_url":c.sonarr_url,"sonarr_key":c.sonarr_key,"radarr_url":c.radarr_url,"radarr_key":c.radarr_key,
        "public_url":c.public_url,"webhook_secret":c.webhook_secret,"ui_lang":c.ui_lang,"libraries":c.libraries,"web_user":c.web_user,"web_password":c.web_password,"notify_discord":c.notify_discord,"notify_ntfy":c.notify_ntfy,"notify_telegram_token":c.notify_telegram_token,"notify_telegram_chat":c.notify_telegram_chat,"notify_applied":c.notify_applied,"notify_missing":c.notify_missing,
        "original":c.original,"accept_neutral":c.accept_neutral,"force":c.force,"anime":c.anime,"auto_apply":c.auto_apply,"servarr_cache":c.servarr_cache,
        "prefer_fallback":c.prefer_fallback,"apply_localized":c.apply_localized,"scan_on_start":c.scan_on_start,
        "interval_min":c.interval_min,"port":c.port,"delay_s":c.delay_s,"cache_days":c.cache_days,"scan_every_h":c.scan_every_h,"web_port":c.web_port})
}

fn cfg_json_masked(c: &Cfg) -> Value {
    let mut v = cfg_json(c);
    for k in SECRET_FIELDS {
        if v[*k].as_str().map_or(false, |s| !s.is_empty()) {
            v[*k] = json!(MASK);
        }
    }
    v
}

/// Applies a settings object sent by the browser on top of `c`.
fn apply_settings(c: &mut Cfg, v: &Value) {
    let mut cur = cfg_json(c);
    for k in STR_FIELDS {
        if let Some(s) = v[*k].as_str() {
            if SECRET_FIELDS.contains(k) && s == MASK {
                continue;
            }
            cur[*k] = json!(s.trim());
        }
    }
    for k in BOOL_FIELDS {
        if let Some(b) = v[*k].as_bool() {
            cur[*k] = json!(b);
        }
    }
    for (k, lo, hi) in NUM_FIELDS {
        if let Some(n) = v[*k].as_u64().or_else(|| v[*k].as_str().and_then(|s| s.trim().parse().ok())) {
            cur[*k] = json!(n.clamp(*lo, *hi));
        }
    }
    if !matches!(cur["ui_lang"].as_str(), Some("en") | Some("fr") | Some("de") | Some("es") | Some("it") | Some("pt") | Some("nl") | Some("pl") | Some("ru") | Some("tr") | Some("ja") | Some("zh")) {
        cur["ui_lang"] = json!("en");
    }
    let s = |k: &str| cur[k].as_str().unwrap_or("").to_string();
    let b = |k: &str| cur[k].as_bool().unwrap_or(false);
    let n = |k: &str| cur[k].as_u64().unwrap_or(0);
    *c = Cfg {
        plex_url: s("plex_url"),
        token: s("token"),
        tmdb_key: s("tmdb_key"),
        lang: s("lang"),
        fallback_lang: s("fallback_lang"),
        original: b("original"),
        accept_neutral: b("accept_neutral"),
        force: b("force"),
        anime: b("anime"),
        fanart_key: s("fanart_key"),
        shoko_url: s("shoko_url"),
        shoko_key: s("shoko_key"),
        interval_min: n("interval_min") as u32,
        port: n("port") as u16,
        delay_s: n("delay_s") as u32,
        auto_apply: b("auto_apply"),
        sonarr_url: s("sonarr_url"),
        sonarr_key: s("sonarr_key"),
        radarr_url: s("radarr_url"),
        radarr_key: s("radarr_key"),
        servarr_cache: b("servarr_cache"),
        public_url: s("public_url"),
        cache_days: n("cache_days") as u32,
        prefer_fallback: b("prefer_fallback"),
        apply_localized: b("apply_localized"),
        webhook_secret: s("webhook_secret"),
        ui_lang: s("ui_lang"),
        libraries: s("libraries"),
        scan_on_start: b("scan_on_start"),
        scan_every_h: n("scan_every_h") as u32,
        web_port: n("web_port") as u16,
        web_user: s("web_user"),
        web_password: s("web_password"),
        notify_discord: s("notify_discord"),
        notify_ntfy: s("notify_ntfy"),
        notify_telegram_token: s("notify_telegram_token"),
        notify_telegram_chat: s("notify_telegram_chat"),
        notify_applied: b("notify_applied"),
        notify_missing: b("notify_missing"),
    };
}

/// Basic-auth header value: WEB_PASSWORD (environment) wins over the password saved from the GUI.
fn compute_auth(cfg: &Cfg) -> Option<String> {
    let env_pw = std::env::var("WEB_PASSWORD").ok().filter(|p| !p.is_empty());
    let (user, pw) = match env_pw {
        Some(p) => (std::env::var("WEB_USER").ok().filter(|u| !u.is_empty()).unwrap_or_else(|| "admin".into()), p),
        None if !cfg.web_password.is_empty() => (if cfg.web_user.is_empty() { "admin".into() } else { cfg.web_user.clone() }, cfg.web_password.clone()),
        None => return None,
    };
    Some(format!("Basic {}", b64(format!("{user}:{pw}").as_bytes())))
}

impl Shared {
    pub fn new(cfg: Cfg, tx: Sender<Msg>) -> Arc<Shared> {
        let auth = RwLock::new(compute_auth(&cfg));
        Arc::new(Shared {
            cfg: RwLock::new(cfg),
            tx,
            st: Mutex::new(State {
                libs: vec![],
                items: vec![],
                items_rev: 0,
                scanning: false,
                auto_scan: false,
                progress: (0, 0, String::new()),
                logs: VecDeque::new(),
                log_seq: 0,
                tmdb_calls: 0,
                cache_hits: 0,
                log_errors: 0,
                busy: false,
                message: String::new(),
                message_ok: true,
                mon_state: "Stopped".into(),
                mon_on: false,
                mon_items: vec![],
                tests: HashMap::new(),
                applying: HashSet::new(),
                cancel: Arc::new(AtomicBool::new(false)),
            }),
            engine: Mutex::new(None),
            restart_lock: Mutex::new(()),
            auth,
        })
    }

    pub fn env(&self) -> Env {
        self.env_with(self.cfg.read().unwrap().clone())
    }

    fn env_with(&self, cfg: Cfg) -> Env {
        Env { tx: self.tx.clone(), repaint: Arc::new(|| {}), cfg }
    }

    /// Processes one message from the engine (called by the main loop only).
    pub fn handle(&self, m: Msg) {
        let mut jobs: Option<Vec<(String, String)>> = None;
        let mut summary = None;
        {
            let mut st = self.st.lock().unwrap();
            match m {
                Msg::Libraries(l) => {
                    st.message = format!("Connected: {} library(ies) found.", l.len());
                    st.message_ok = true;
                    st.libs = l;
                    st.busy = false;
                }
                Msg::Item(i) => {
                    st.items.push(i);
                    st.items_rev += 1;
                }
                Msg::ScanStart(n) => {
                    st.progress = (0, n, String::new());
                    st.scanning = true;
                }
                Msg::Progress(d, n, t) => st.progress = (d, n, t),
                Msg::ScanDone => {
                    st.items.sort_by_key(|i| i.title.to_lowercase());
                    st.items_rev += 1;
                    st.scanning = false;
                    st.busy = false;
                    st.message = format!("{} titles analyzed.", st.items.len());
                    st.message_ok = true;
                    let c = |s: Status| st.items.iter().filter(|i| i.status == s).count();
                    summary = Some(format!(
                        "Summary: {} titles · {} OK · {} to fix · {} logo available · {} without logo · {} errors",
                        st.items.len(), c(Status::HasLogo), c(Status::Fallback), c(Status::Localized), c(Status::NoneAnywhere), c(Status::Error)
                    ));
                    if st.auto_scan && self.cfg.read().unwrap().auto_apply {
                        let j: Vec<(String, String)> = st
                            .items
                            .iter()
                            .filter(|i| i.status == Status::Fallback && !i.full_url.is_empty() && !st.applying.contains(&i.id))
                            .map(|i| (i.id.clone(), i.full_url.clone()))
                            .collect();
                        for (id, _) in &j {
                            st.applying.insert(id.clone());
                        }
                        if !j.is_empty() {
                            jobs = Some(j);
                        }
                    }
                }
                Msg::Applied(id, s, n) => {
                    st.applying.remove(&id);
                    for i in st.items.iter_mut().filter(|i| i.id == id) {
                        i.status = s;
                        i.note = n.clone();
                    }
                    st.items_rev += 1;
                }
                Msg::Log(e) => {
                    println!("[{}] {:<12} {}{}", e.t, e.kind, if e.ok { "" } else { "ERROR " }, e.msg);
                    if e.kind == "TMDB" {
                        st.tmdb_calls += 1;
                    }
                    if e.kind == "Cache" {
                        st.cache_hits += 1;
                    }
                    if !e.ok {
                        st.log_errors += 1;
                    }
                    st.log_seq += 1;
                    let n = st.log_seq;
                    st.logs.push_back((n, e));
                    while st.logs.len() > 5000 {
                        st.logs.pop_front();
                    }
                }
                Msg::Monitor(t, i) => {
                    st.mon_items.insert(0, (t, i));
                    st.mon_items.truncate(200);
                }
                Msg::MonState(s) => {
                    st.mon_on = s.starts_with("Active");
                    st.mon_state = s;
                }
                Msg::Fail(e) => {
                    st.message = e;
                    st.message_ok = false;
                    st.busy = false;
                    st.scanning = false;
                }
                Msg::Idle => st.busy = false,
                Msg::Test(k, ok, m) => {
                    st.tests.insert(k, (Some(ok), m));
                }
            }
        }
        if let Some(s) = summary {
            self.env().log("Info", true, s);
        }
        if let Some(j) = jobs {
            let env = self.env();
            std::thread::spawn(move || apply_many(env, j));
        }
    }

    /// (Re)starts the background engine: Plex monitoring, Sonarr/Radarr webhook and, at launch, the full scan.
    pub fn restart_engine(self: &Arc<Self>, run: bool, startup_scan: bool) {
        let sh = self.clone();
        std::thread::spawn(move || {
            let _g = sh.restart_lock.lock().unwrap();
            if let Some(old) = sh.engine.lock().unwrap().take() {
                old.stop.store(true, Ordering::SeqCst);
                old.cancel.store(true, Ordering::SeqCst);
                std::thread::sleep(Duration::from_millis(1500));
            }
            let cfg = sh.cfg.read().unwrap().clone();
            let env = sh.env_with(cfg.clone());
            if !run {
                env.send(Msg::MonState("Stopped".into()));
                return;
            }
            if cfg.token.is_empty() || cfg.tmdb_key.is_empty() {
                env.log("Info", true, "Not configured: set the Plex token and the TMDB key in Settings > Connectors");
                env.send(Msg::MonState("Not configured".into()));
                return;
            }
            if cfg.force && cfg.auto_apply {
                env.log("Warning", false, "Re-analyse existing + auto-apply also replaces logos that are already present, including hand-picked ones");
            }
            if cfg.webhook_secret.is_empty() {
                env.log("Info", true, "No webhook secret set: the webhook accepts any request from the network");
            }
            let eng = Engine { stop: Arc::new(AtomicBool::new(false)), cancel: Arc::new(AtomicBool::new(false)) };
            *sh.engine.lock().unwrap() = Some(eng.clone());
            let sh2 = sh.clone();
            std::thread::spawn(move || engine_main(sh2, cfg, eng, startup_scan));
        });
    }

    fn start_scan(self: &Arc<Self>, lib: String) -> Result<(), String> {
        let cancel = {
            let mut st = self.st.lock().unwrap();
            if st.scanning {
                return Err("An analysis is already running".into());
            }
            st.scanning = true;
            st.auto_scan = false;
            st.items.clear();
            st.items_rev += 1;
            st.progress = (0, 0, String::new());
            st.message = "Analysis started…".into();
            st.message_ok = true;
            st.cancel = Arc::new(AtomicBool::new(false));
            st.cancel.clone()
        };
        let env = self.env();
        std::thread::spawn(move || scan(env, lib, cancel));
        Ok(())
    }
}

fn engine_main(sh: Arc<Shared>, cfg: Cfg, eng: Engine, startup_scan: bool) {
    let env = sh.env_with(cfg.clone());
    let wanted: Vec<String> = cfg.libraries.split(',').map(|x| x.trim().to_lowercase()).filter(|x| !x.is_empty()).collect();
    let all: Vec<(String, String)> = loop {
        if eng.stop.load(Ordering::SeqCst) {
            return;
        }
        match plex_get(&env, "/library/sections") {
            Ok(v) => {
                break v["MediaContainer"]["Directory"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default()
                    .iter()
                    .filter(|d| matches!(d["type"].as_str(), Some("show") | Some("movie")))
                    .map(|d| (d["key"].as_str().unwrap_or("").to_string(), d["title"].as_str().unwrap_or("").to_string()))
                    .collect()
            }
            Err(_) => {
                env.log("Info", false, "Plex unreachable, retrying in 30 s");
                for _ in 0..30 {
                    if eng.stop.load(Ordering::SeqCst) {
                        return;
                    }
                    std::thread::sleep(Duration::from_secs(1));
                }
            }
        }
    };
    env.send(Msg::Libraries(all.clone()));
    let libs: Vec<(String, String)> = all.into_iter().filter(|(k, t)| wanted.is_empty() || wanted.contains(&k.to_lowercase()) || wanted.contains(&t.to_lowercase())).collect();
    env.log("Info", true, format!("Followed libraries: {}", libs.iter().map(|l| l.1.clone()).collect::<Vec<_>>().join(", ")));
    {
        let keys: Vec<String> = libs.iter().map(|l| l.0.clone()).collect();
        let (e, stop) = (env.clone(), eng.stop.clone());
        std::thread::spawn(move || monitor(e, keys, stop, Arc::new(AtomicU64::new(0))));
    }
    let mut first = cfg.scan_on_start && startup_scan;
    loop {
        if first {
            let mut cleared = false;
            for (k, t) in &libs {
                if eng.stop.load(Ordering::SeqCst) || eng.cancel.load(Ordering::SeqCst) {
                    return;
                }
                {
                    let mut st = sh.st.lock().unwrap();
                    if st.scanning {
                        continue;
                    }
                    if !cleared {
                        st.items.clear();
                        st.items_rev += 1;
                        cleared = true;
                    }
                    st.auto_scan = true;
                    st.scanning = true;
                }
                env.log("Info", true, format!("Full analysis: {t}"));
                scan(env.clone(), k.clone(), eng.cancel.clone());
            }
        }
        first = true;
        if cfg.scan_every_h == 0 {
            break;
        }
        for _ in 0..(cfg.scan_every_h as u64 * 3600) {
            if eng.stop.load(Ordering::SeqCst) {
                return;
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    }
}

// ---------- HTTP ----------
fn json_resp(code: u16, v: Value) -> Response<std::io::Cursor<Vec<u8>>> {
    Response::from_string(v.to_string())
        .with_status_code(code)
        .with_header(Header::from_bytes(&b"Content-Type"[..], &b"application/json; charset=utf-8"[..]).unwrap())
        .with_header(Header::from_bytes(&b"Cache-Control"[..], &b"no-store"[..]).unwrap())
}

fn query_param(url: &str, key: &str) -> Option<String> {
    url.split_once('?')?.1.split('&').find_map(|kv| kv.strip_prefix(&format!("{key}=")).map(String::from))
}

fn handle_request(sh: &Arc<Shared>, mut rq: Request) {
    let url0 = rq.url().to_string();
    if url0 == "/healthz" {
        let _ = rq.respond(Response::from_string("ok"));
        return;
    }
    let expected_auth = sh.auth.read().unwrap().clone();
    if let Some(expected) = &expected_auth {
        let ok = rq.headers().iter().any(|h| h.field.equiv("Authorization") && h.value.as_str() == expected);
        if !ok {
            let _ = rq.respond(
                Response::from_string("Authentication required")
                    .with_status_code(401)
                    .with_header(Header::from_bytes(&b"WWW-Authenticate"[..], &b"Basic realm=\"ClearLogo Fallback\""[..]).unwrap()),
            );
            return;
        }
    }
    let url = rq.url().to_string();
    let path = url.split('?').next().unwrap_or("").to_string();
    let method = rq.method().clone();
    if method == Method::Get && (path == "/" || path == "/index.html") {
        let _ = rq.respond(
            Response::from_string(INDEX)
                .with_header(Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..]).unwrap())
                .with_header(Header::from_bytes(&b"Cache-Control"[..], &b"no-cache"[..]).unwrap()),
        );
        return;
    }
    if method == Method::Get && path == "/api/export.csv" {
        let st = sh.st.lock().unwrap();
        let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
        let mut out = String::from("id,title,year,status,source,note\n");
        for i in &st.items {
            out.push_str(&format!("{},{},{},{},{},{}\n", i.id, q(&i.title), i.year, status_str(i.status), q(&i.source), q(&i.note)));
        }
        let _ = rq.respond(
            Response::from_string(out)
                .with_header(Header::from_bytes(&b"Content-Type"[..], &b"text/csv; charset=utf-8"[..]).unwrap())
                .with_header(Header::from_bytes(&b"Content-Disposition"[..], &b"attachment; filename=\"clearlogo-titles.csv\""[..]).unwrap()),
        );
        return;
    }
    if method == Method::Get && path == "/api/plexlogo" {
        let id = query_param(&url, "id").unwrap_or_default();
        let cur = sh.st.lock().unwrap().items.iter().find(|i| i.id == id).map(|i| i.cur.clone()).unwrap_or_default();
        if cur.is_empty() || !cur.starts_with('/') {
            let _ = rq.respond(Response::from_string("").with_status_code(404));
            return;
        }
        let cfg = sh.cfg.read().unwrap().clone();
        let u = format!("{}{}?X-Plex-Token={}", cfg.plex_url.trim_end_matches('/'), cur, enc(&cfg.token));
        match ureq::get(&u).timeout(Duration::from_secs(15)).call() {
            Ok(r) => {
                let ct = r.content_type().to_string();
                let mut buf = Vec::new();
                use std::io::Read;
                let _ = r.into_reader().take(5_000_000).read_to_end(&mut buf);
                let _ = rq.respond(
                    Response::from_data(buf)
                        .with_header(Header::from_bytes(&b"Content-Type"[..], ct.as_bytes()).unwrap())
                        .with_header(Header::from_bytes(&b"Cache-Control"[..], &b"max-age=300"[..]).unwrap()),
                );
            }
            Err(_) => {
                let _ = rq.respond(Response::from_string("").with_status_code(502));
            }
        }
        return;
    }
    let mut body = Value::Null;
    if method == Method::Post {
        // A custom header forces a CORS preflight, so other websites cannot post to this API from a browser.
        if !rq.headers().iter().any(|h| h.field.equiv("X-Requested-With")) {
            let _ = rq.respond(json_resp(403, json!({"error":"Missing X-Requested-With header"})));
            return;
        }
        let mut s = String::new();
        let _ = rq.as_reader().take(1_000_000).read_to_string(&mut s);
        body = serde_json::from_str(&s).unwrap_or(Value::Null);
    }
    let (code, v) = route(sh, &method, &path, &url, &body);
    let _ = rq.respond(json_resp(code, v));
}

fn route(sh: &Arc<Shared>, method: &Method, path: &str, url: &str, body: &Value) -> (u16, Value) {
    match (method, path) {
        (Method::Get, "/api/state") => {
            let cfg = sh.cfg.read().unwrap().clone();
            let st = sh.st.lock().unwrap();
            let c = |s: Status| st.items.iter().filter(|i| i.status == s).count();
            (
                200,
                json!({
                    "version": env!("CARGO_PKG_VERSION"),
                    "configured": !cfg.token.is_empty() && !cfg.tmdb_key.is_empty(),
                    "ui_lang": cfg.ui_lang,
                    "libs": st.libs.iter().map(|(k, t)| json!({"key":k,"title":t})).collect::<Vec<_>>(),
                    "scanning": st.scanning, "busy": st.busy,
                    "progress": {"done": st.progress.0, "total": st.progress.1, "title": st.progress.2},
                    "message": st.message, "message_ok": st.message_ok,
                    "mon_state": st.mon_state, "mon_on": st.mon_on,
                    "tmdb_calls": st.tmdb_calls, "cache_hits": st.cache_hits, "errors": st.log_errors,
                    "items_rev": st.items_rev, "logs_seq": st.log_seq,
                    "mon_items": st.mon_items.iter().map(|(t, i)| json!({"t": t, "item": item_json(i)})).collect::<Vec<_>>(),
                    "counts": {"total": st.items.len(), "ok": c(Status::HasLogo), "fix": c(Status::Fallback), "available": c(Status::Localized),
                               "none": c(Status::NoneAnywhere), "applied": c(Status::Done), "error": c(Status::Error), "ignored": c(Status::Ignored)},
                    "tests": st.tests.iter().map(|(k, (ok, m))| (k.clone(), json!({"ok": ok, "msg": m}))).collect::<serde_json::Map<_, _>>(),
                    "data_dir": data_dir().map(|d| d.display().to_string()).unwrap_or_default(),
                    "auth": sh.auth.read().unwrap().is_some(), "auth_env": std::env::var("WEB_PASSWORD").map_or(false, |p| !p.is_empty()),
                }),
            )
        }
        (Method::Get, "/api/items") => {
            let st = sh.st.lock().unwrap();
            (200, json!({"rev": st.items_rev, "items": st.items.iter().map(item_json).collect::<Vec<_>>()}))
        }
        (Method::Get, "/api/logs") => {
            let after: u64 = query_param(url, "after").and_then(|a| a.parse().ok()).unwrap_or(0);
            let st = sh.st.lock().unwrap();
            let mut rows: Vec<Value> = st.logs.iter().filter(|(n, _)| *n > after).map(|(n, l)| json!({"n":n,"t":l.t,"kind":l.kind,"ok":l.ok,"msg":l.msg})).collect();
            if rows.len() > 1500 {
                rows.drain(0..rows.len() - 1500);
            }
            (200, json!({"seq": st.log_seq, "logs": rows}))
        }
        (Method::Post, "/api/secret") => match body["k"].as_str() {
            Some(k) if SECRET_FIELDS.contains(&k) => (200, json!({"value": cfg_json(&sh.cfg.read().unwrap())[k]})),
            _ => (400, json!({"error": "unknown field"})),
        },
        (Method::Get, "/api/history") => {
            let st = sh.st.lock().unwrap();
            let name = |id: &str| st.items.iter().map(|i| (&i.id, &i.title)).chain(st.mon_items.iter().map(|(_, i)| (&i.id, &i.title))).find(|(i, _)| i.as_str() == id).map(|(_, t)| t.clone()).unwrap_or_else(|| format!("#{id}"));
            let h = history().lock().unwrap();
            let v: Vec<Value> = h.iter().rev().take(300).map(|e| json!({"t":e.t,"id":e.id,"title":name(&e.id),"undoable":!e.prev.is_empty() && !e.undone,"undone":e.undone,"had_prev":!e.prev.is_empty()})).collect();
            (200, json!({"items": v}))
        }
        (Method::Post, "/api/undo") => {
            let id = body["id"].as_str().unwrap_or("").to_string();
            match undo_logo(&sh.env(), &id) {
                Ok(_) => {
                    let mut st = sh.st.lock().unwrap();
                    for i in st.items.iter_mut().filter(|i| i.id == id) {
                        i.status = Status::Fallback;
                        i.note = "Restored — ready to apply".into();
                    }
                    st.items_rev += 1;
                    (200, json!({"ok": true}))
                }
                Err(e) => (409, json!({"error": e})),
            }
        }
        (Method::Post, "/api/password") => {
            if std::env::var("WEB_PASSWORD").map_or(false, |p| !p.is_empty()) {
                (409, json!({"error": "The password is set by the WEB_PASSWORD environment variable"}))
            } else {
                let user = body["user"].as_str().unwrap_or("admin").trim().to_string();
                let pw = body["password"].as_str().unwrap_or("").to_string();
                let mut c = sh.cfg.write().unwrap();
                c.web_user = if user.is_empty() { "admin".into() } else { user };
                c.web_password = pw;
                c.save();
                *sh.auth.write().unwrap() = compute_auth(&c);
                (200, json!({"ok": true, "auth": !c.web_password.is_empty()}))
            }
        }
        (Method::Post, "/api/notify_test") => {
            let errs = notify(&sh.env(), "ClearLogo Fallback: test notification ✅");
            let c = sh.cfg.read().unwrap();
            if c.notify_discord.is_empty() && c.notify_ntfy.is_empty() && (c.notify_telegram_token.is_empty() || c.notify_telegram_chat.is_empty()) {
                (200, json!({"ok": false, "msg": "No notification target configured"}))
            } else if errs.is_empty() {
                (200, json!({"ok": true, "msg": "Notification sent"}))
            } else {
                (200, json!({"ok": false, "msg": errs.join(" · ")}))
            }
        }
        (Method::Get, "/api/settings") => (200, cfg_json_masked(&sh.cfg.read().unwrap())),
        (Method::Post, "/api/settings") => {
            let (old, new) = {
                let mut c = sh.cfg.write().unwrap();
                let old = cfg_json(&c);
                apply_settings(&mut c, body);
                c.save();
                (old, cfg_json(&c))
            };
            if old != new {
                sh.restart_engine(true, false);
            }
            (200, json!({"ok": true, "web_port_changed": old["web_port"] != new["web_port"]}))
        }
        (Method::Post, "/api/libraries") => {
            sh.st.lock().unwrap().busy = true;
            let env = sh.env();
            std::thread::spawn(move || list_libraries(&env));
            (200, json!({"ok": true}))
        }
        (Method::Post, "/api/scan") => match body["lib"].as_str() {
            Some(l) if !l.is_empty() => match sh.start_scan(l.to_string()) {
                Ok(_) => (200, json!({"ok": true})),
                Err(e) => (409, json!({"error": e})),
            },
            _ => (400, json!({"error": "lib is required"})),
        },
        (Method::Post, "/api/cancel") => {
            sh.st.lock().unwrap().cancel.store(true, Ordering::SeqCst);
            (200, json!({"ok": true}))
        }
        (Method::Post, "/api/apply") => {
            let ids: Vec<String> = body["ids"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            let all = body["all"].as_bool().unwrap_or(false);
            let jobs: Vec<(String, String)> = {
                let mut st = sh.st.lock().unwrap();
                let j: Vec<(String, String)> = st
                    .items
                    .iter()
                    .filter(|i| i.status == Status::Fallback && !i.full_url.is_empty() && (all || ids.contains(&i.id)) && !st.applying.contains(&i.id))
                    .map(|i| (i.id.clone(), i.full_url.clone()))
                    .collect();
                for (id, _) in &j {
                    st.applying.insert(id.clone());
                }
                if !j.is_empty() {
                    st.busy = true;
                }
                j
            };
            let n = jobs.len();
            if n > 0 {
                let env = sh.env();
                std::thread::spawn(move || apply_many(env, jobs));
            }
            (200, json!({"ok": true, "count": n}))
        }
        (Method::Post, "/api/ignore") => {
            let ids: Vec<String> = body["ids"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            let on = body["ignore"].as_bool().unwrap_or(true);
            let mut st = sh.st.lock().unwrap();
            let want = if on { Status::Fallback } else { Status::Ignored };
            let targets: Vec<String> = st.items.iter().filter(|i| i.status == want && ids.contains(&i.id)).map(|i| i.id.clone()).collect();
            set_ignored(&targets, on);
            for it in st.items.iter_mut().filter(|i| targets.contains(&i.id)) {
                if on {
                    it.status = Status::Ignored;
                    it.note = "Ignored by you".into();
                } else {
                    it.status = Status::Fallback;
                    it.note = "Restored — ready to apply".into();
                }
            }
            st.items_rev += 1;
            (200, json!({"ok": true, "count": targets.len()}))
        }
        (Method::Post, "/api/test") => {
            let which = body["service"].as_str().unwrap_or("").to_string();
            let (ok, msg) = test_service(&sh.env(), &which);
            sh.st.lock().unwrap().tests.insert(which, (Some(ok), msg.clone()));
            (200, json!({"ok": ok, "msg": msg}))
        }
        (Method::Post, "/api/webhook") => {
            let radarr = body["service"].as_str() == Some("radarr");
            let id = if radarr { "radarr" } else { "sonarr" };
            let (ok, msg) = match register_webhook(&sh.env(), radarr) {
                Ok(m) => (true, m),
                Err(e) => (false, e),
            };
            sh.st.lock().unwrap().tests.insert(id.into(), (Some(ok), msg.clone()));
            (200, json!({"ok": ok, "msg": msg}))
        }
        (Method::Post, "/api/monitor") => {
            let on = body["on"].as_bool().unwrap_or(true);
            sh.restart_engine(on, false);
            (200, json!({"ok": true}))
        }
        (Method::Post, "/api/logs/clear") => {
            let mut st = sh.st.lock().unwrap();
            st.logs.clear();
            st.tmdb_calls = 0;
            st.cache_hits = 0;
            st.log_errors = 0;
            (200, json!({"ok": true}))
        }
        _ => (404, json!({"error": "Not found"})),
    }
}

/// Starts the HTTP server (blocking accept loops run on worker threads).
pub fn spawn(sh: Arc<Shared>) {
    let port = sh.cfg.read().unwrap().web_port;
    let server = match Server::http(("0.0.0.0", port)) {
        Ok(s) => Arc::new(s),
        Err(e) => {
            eprintln!("Cannot start the web GUI on port {port}: {e}");
            std::process::exit(2);
        }
    };
    println!("Web GUI listening on http://0.0.0.0:{port}{}", if sh.auth.read().unwrap().is_some() { " (password protected)" } else { " (no password: set WEB_PASSWORD to protect it)" });
    for _ in 0..6 {
        let (server, sh) = (server.clone(), sh.clone());
        std::thread::spawn(move || {
            while let Ok(rq) = server.recv() {
                handle_request(&sh, rq);
            }
        });
    }
}
