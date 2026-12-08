//! Server mode (no desktop window): browser GUI, Plex monitoring and the Sonarr/Radarr webhook.
//! Settings come from `config.json` (managed in the web GUI); environment variables, when set, override them at startup.
use crate::api::*;
use crate::web::Shared;
use std::sync::mpsc::channel;

fn var(k: &str) -> Option<String> {
    std::env::var(k).ok().filter(|v| !v.trim().is_empty())
}
fn flag(k: &str) -> Option<bool> {
    var(k).map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes" | "on"))
}

fn config() -> Cfg {
    let mut c = Cfg::load();
    if let Some(v) = var("PLEX_URL") { c.plex_url = v }
    if let Some(v) = var("PLEX_TOKEN") { c.token = v }
    if let Some(v) = var("TMDB_KEY") { c.tmdb_key = v }
    if let Some(v) = var("LIBRARY_LANG") { c.lang = v }
    if let Some(v) = var("FALLBACK_LANG") { c.fallback_lang = v }
    if let Some(v) = var("UI_LANG") { c.ui_lang = v }
    if let Some(v) = var("LAST_RESORT") { c.original = v.to_lowercase().starts_with("orig") }
    if let Some(v) = flag("ACCEPT_NEUTRAL") { c.accept_neutral = v }
    if let Some(v) = flag("ANIME") { c.anime = v }
    if let Some(v) = var("FANART_KEY") { c.fanart_key = v }
    if let Some(v) = var("SHOKO_URL") { c.shoko_url = v }
    if let Some(v) = var("SHOKO_KEY") { c.shoko_key = v }
    if let Some(v) = var("INTERVAL_MIN").and_then(|v| v.parse().ok()) { c.interval_min = v }
    if let Some(v) = var("WEBHOOK_PORT").and_then(|v| v.parse().ok()) { c.port = v }
    if let Some(v) = var("WEB_PORT").and_then(|v| v.parse().ok()) { c.web_port = v }
    if let Some(v) = var("DELAY_S").and_then(|v| v.parse().ok()) { c.delay_s = v }
    if let Some(v) = flag("AUTO_APPLY") { c.auto_apply = v }
    if let Some(v) = var("SONARR_URL") { c.sonarr_url = v }
    if let Some(v) = var("SONARR_KEY") { c.sonarr_key = v }
    if let Some(v) = var("RADARR_URL") { c.radarr_url = v }
    if let Some(v) = var("RADARR_KEY") { c.radarr_key = v }
    if let Some(v) = var("PUBLIC_URL") { c.public_url = v }
    if let Some(v) = flag("SERVARR_CACHE") { c.servarr_cache = v }
    if let Some(v) = var("CACHE_DAYS").and_then(|v| v.parse().ok()) { c.cache_days = v }
    if let Some(v) = flag("REANALYSE_EXISTING") { c.force = v }
    if let Some(v) = flag("PREFER_FALLBACK") { c.prefer_fallback = v }
    if let Some(v) = flag("APPLY_LOCALIZED") { c.apply_localized = v }
    if let Some(v) = var("WEBHOOK_SECRET") { c.webhook_secret = v }
    if let Some(v) = var("LIBRARIES") { c.libraries = v }
    if let Some(v) = flag("FULL_SCAN_ON_START") { c.scan_on_start = v }
    if let Some(v) = var("FULL_SCAN_EVERY_H").and_then(|v| v.parse().ok()) { c.scan_every_h = v }
    c
}

pub fn run() {
    let cfg = config();
    println!(
        "ClearLogo Fallback {} (server) — library language {} / fallback {} / last resort {}",
        env!("CARGO_PKG_VERSION"), cfg.lang, cfg.fallback_lang, if cfg.original { "original language" } else { "no logo" }
    );
    let (tx, rx) = channel();
    let shared = Shared::new(cfg, tx);
    crate::web::spawn(shared.clone());
    shared.restart_engine(true, true);
    while let Ok(m) = rx.recv() {
        shared.handle(m);
    }
}
