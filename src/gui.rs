use crate::api::*;
use crate::icons;
use eframe::egui::{self, vec2, Color32, Image, RichText};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

const ORANGE: Color32 = Color32::from_rgb(229, 160, 13);
const BG: Color32 = Color32::from_rgb(22, 24, 28);
const PANEL: Color32 = Color32::from_rgb(30, 33, 39);
const CARD: Color32 = Color32::from_rgb(38, 42, 50);
const TXT2: Color32 = Color32::from_rgb(150, 156, 168);
const GREEN: Color32 = Color32::from_rgb(98, 196, 130);
const BLUE: Color32 = Color32::from_rgb(110, 165, 235);
const RED: Color32 = Color32::from_rgb(224, 94, 94);


static EN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn en() -> bool {
    EN.load(Ordering::Relaxed)
}

/// Traduit un texte de l'interface (le français est la langue d'origine).
fn t(fr: &'static str) -> &'static str {
    if !en() {
        return fr;
    }
    match fr {
        "(0 = toujours redemander)" => "(0 = always ask again)",
        "Accepter les logos sans langue" => "Accept logos with no language",
        "Adresses et ports utilisés pour suivre les nouveaux ajouts." => "Addresses and ports used to follow new additions.",
        "Adresse de cette application, vue par Sonarr/Radarr" => "Address of this app, as seen by Sonarr/Radarr",
        "AniList (sans clé)" => "AniList (no key)",
        "Animes : relie le titre à AniDB puis à son identifiant TMDB. Non testé sur un vrai serveur." => "Anime: maps the title to AniDB, then to its TMDB id. Not tested on a real server.",
        "Appliquer automatiquement le logo de secours" => "Apply the fallback logo automatically",
        "Appliquer" => "Apply",
        "Appliqué" => "Applied",
        "Appliqués" => "Applied",
        "Attention : les logos choisis à la main dans Plex peuvent être remplacés." => "Warning: logos you picked by hand in Plex may be replaced.",
        "Banque de logos communautaire, riche pour les animes (clé gratuite)." => "Community logo library, rich for anime (free key).",
        "Bibliothèque" => "Library",
        "Bibliothèques :" => "Libraries:",
        "Brancher Sonarr / Radarr (facultatif)" => "Connect Sonarr / Radarr (optional)",
        "Cache et priorités" => "Cache and priorities",
        "Chercher aussi des logos pour les animes (Shoko, Fanart.tv, AniList)" => "Also look for anime logos (Shoko, Fanart.tv, AniList)",
        "Clé API (v3) ou jeton d'accès (v4, commence par eyJ), depuis themoviedb.org/settings/api." => "API key (v3) or access token (v4, starts with eyJ), from themoviedb.org/settings/api.",
        "Confirme qu'un titre est un anime et donne ses noms alternatifs pour retrouver une fiche TMDB mieux fournie. N'héberge pas de logos." => "Confirms a title is an anime and gives its alternate names to find a better TMDB entry. Hosts no logos.",
        "Connectez-vous, choisissez une bibliothèque, puis cliquez sur Analyser." => "Connect, pick a library, then click Analyze.",
        "Connecteurs" => "Connectors",
        "Créer le webhook dans Sonarr" => "Create the webhook in Sonarr",
        "Créer le webhook dans Radarr" => "Create the webhook in Radarr",
        "Charger les bibliothèques" => "Load libraries",
        "Démarrer la surveillance" => "Start monitoring",
        "Arrêter" => "Stop monitoring",
        "Analyser" => "Analyze",
        "Dossier introuvable." => "Folder not found.",
        "Délai après un import" => "Delay after an import",
        "Détecte les nouveaux titres ajoutés à Plex (vérification régulière, ou tout de suite quand Sonarr / Radarr préviennent) et applique le logo de secours." => "Detects new titles added to Plex (regular checks, or right away when Sonarr / Radarr notify) and applies the fallback logo.",
        "Effacer" => "Clear",
        "Enregistrer" => "Save",
        "Films : même principe que Sonarr." => "Movies: same principle as Sonarr.",
        "Garder les réponses TMDB" => "Keep TMDB responses",
        "Général" => "General",
        "Journal en direct" => "Live log",
        "L'onglet Logs montre les 5 000 dernières lignes de cette session ; le fichier journal garde l'historique. Les clés sont masquées dans le journal mais enregistrées en clair dans les réglages." => "The Logs tab shows the last 5,000 lines of this session; the log file keeps the history. Keys are masked in the log but stored in plain text in the settings.",
        "Laisser sans logo" => "Leave without a logo",
        "Langue de la bibliothèque" => "Library language",
        "Langue de secours" => "Fallback language",
        "Langue de l'application" => "App language",
        "Choisissez la langue de l'interface. Les messages du journal et certaines notes restent en français." => "Choose the interface language. Log messages and some notes stay in French.",
        "Les réglages sont aussi enregistrés au lancement d'une analyse et à la fermeture." => "Settings are also saved when an analysis starts and on exit.",
        "Ordre : logo déjà dans Plex, puis cache Sonarr / Radarr, puis réponses TMDB gardées localement, puis appels externes." => "Order: logo already in Plex, then Sonarr / Radarr cache, then locally kept TMDB responses, then external calls.",
        "Ouvrir le dossier" => "Open folder",
        "Où sont rangés vos données sur cet ordinateur." => "Where your data is stored on this computer.",
        "Paramètres" => "Settings",
        "Port d'écoute du webhook" => "Webhook listening port",
        "Prendre la langue originale" => "Use the original language",
        "Préférer la langue de secours même si un logo existe dans la langue de la bibliothèque" => "Prefer the fallback language even if a logo exists in the library language",
        "Préférer le logo en cache Sonarr / Radarr comme logo de secours (valable si la langue de secours est l'anglais)" => "Prefer the Sonarr / Radarr cached logo as the fallback (only if the fallback language is English)",
        "Renseignez d'abord Plex et TMDB dans l'onglet Paramètres." => "First fill in Plex and TMDB in the Settings tab.",
        "Rien de détecté pour l'instant." => "Nothing detected yet.",
        "Règle appliquée" => "Rule applied",
        "Réanalyser aussi les titres qui ont déjà un logo" => "Also re-analyze titles that already have a logo",
        "Si TMDB n'a aucun logo dans la langue de la bibliothèque, le meilleur logo de la langue de secours (puis sans langue, puis langue originale selon vos choix) est envoyé à Plex. Pour les animes, des sources en plus sont consultées (onglet Paramètres)." => "If TMDB has no logo in the library language, the best logo in the fallback language (then no language, then original language depending on your choices) is sent to Plex. For anime, extra sources are consulted (Settings tab).",
        "Si rien n'est disponible" => "If nothing is available",
        "Stockage" => "Storage",
        "Suivre" => "Follow",
        "Surveillance active" => "Monitoring active",
        "Surveillance des ajouts" => "Monitoring new additions",
        "Surveillance et webhook" => "Monitoring and webhook",
        "Secret du webhook (facultatif)" => "Webhook secret (optional)",
        "Séries : fournit ses logos déjà en cache et l'identifiant TMDB, et prévient dès qu'un épisode est importé." => "TV: provides its cached logos and the TMDB id, and notifies as soon as an episode is imported.",
        "Tester" => "Test",
        "Tous" => "All",
        "Tous les services au même endroit. Les images déjà en cache chez Sonarr / Radarr et les réponses TMDB déjà reçues sont utilisées avant tout nouvel appel externe." => "All services in one place. Images already cached by Sonarr / Radarr and TMDB responses already received are used before any new external call.",
        "Une langue de secours plutôt que pas de logo du tout" => "A fallback language rather than no logo at all",
        "Votre serveur Plex et son jeton (X-Plex-Token)." => "Your Plex server and its token (X-Plex-Token).",
        "Vérifier Plex toutes les" => "Check Plex every",
        "Titres" => "Titles",
        "Surveillance" => "Monitoring",
        "Logs" => "Logs",
        "À corriger" => "To fix",
        "Logo dispo" => "Logo available",
        "Aucun" => "None",
        "Erreur" => "Error",
        "Erreurs" => "Errors",
        "Non testé" => "Not tested",
        "Test en cours…" => "Testing…",
        "Création du webhook…" => "Creating webhook…",
        "Adresse" => "Address",
        "Jeton" => "Token",
        "Clé ou jeton" => "Key or token",
        "Clé API" => "API key",
        "Adresse (ex. http://192.168.1.10:8989)" => "Address (e.g. http://192.168.1.10:8989)",
        "Adresse (ex. http://192.168.1.10:7878)" => "Address (e.g. http://192.168.1.10:7878)",
        "Adresse (ex. http://192.168.1.10:8111)" => "Address (e.g. http://192.168.1.10:8111)",
        "Réglages" => "Settings file",
        "Cache TMDB" => "TMDB cache",
        "Journal (conservé, 5 Mo max.)" => "Log (kept, 5 MB max.)",
        _ => fr,
    }
}

/// Traduit les messages d'état courants produits par le moteur (le reste reste en français).
fn tr_dyn(s: &str) -> String {
    if !en() {
        return s.to_string();
    }
    let mut o = s.to_string();
    for (a, b) in [
        ("Stopped", "Stopped"),
        ("Démarrage…", "Starting…"),
        ("Actif — dernière vérification", "Active — last check"),
        ("Actif —", "Active —"),
        ("titres connus", "known titles"),
        ("Logo déjà présent dans Plex", "Logo already in Plex"),
        ("Logo appliqué dans Plex", "Logo applied in Plex"),
        ("Aucun logo trouvé nulle part", "No logo found anywhere"),
        ("Appliqué automatiquement", "Applied automatically"),
        ("Logo trouvé via", "Logo found via"),
        ("Aucun logo «", "No «"),
        ("» — logo", "» logo —"),
        ("disponible", "available"),
        ("de secours", "fallback"),
        ("sans langue", "no language"),
        ("en langue originale", "original language"),
        ("Un logo «", "A «"),
        ("» existe sur TMDB, mais Plex ne l'a pas pris", "» logo exists on TMDB, but Plex did not take it"),
        ("Échec :", "Failed:"),
    ] {
        o = o.replace(a, b);
    }
    o
}

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Titres,
    Logs,
    Surveillance,
    Settings,
}

struct App {
    cfg: Cfg,
    tab: Tab,
    settings_tab: u8,
    libs: Vec<(String, String)>,
    lib_sel: usize,
    items: Vec<Item>,
    filter: Option<Status>,
    log: String,
    busy: bool,
    scanning: bool,
    progress: (usize, usize, String),
    cancel: Arc<AtomicBool>,
    logs: Vec<LogEntry>,
    log_filter: usize,
    log_follow: bool,
    tmdb_calls: usize,
    cache_hits: usize,
    tests: std::collections::HashMap<String, (Option<bool>, String)>,
    log_errors: usize,
    mon_on: bool,
    mon_stop: Arc<AtomicBool>,
    mon_kick: Arc<AtomicU64>,
    mon_libs: Vec<bool>,
    mon_items: Vec<(String, Item)>,
    mon_state: String,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    shot: Option<String>,
    frames: u32,
}

fn lang_name(code: &str) -> &'static str {
    icons::LANGS.iter().find(|l| l.0 == code).map(|l| l.1).unwrap_or("Autre")
}

fn demo_items() -> Vec<Item> {
    let mk = |t: &str, y: &str, s: Status, n: &str, src: &str, anime: bool| Item {
        id: t.into(),
        title: t.into(),
        year: y.into(),
        status: s,
        full_url: String::new(),
        preview: String::new(),
        source: src.into(),
        anime,
        note: n.into(),
        lib: String::new(),
        added: 0,
        cur: String::new(),
    };
    vec![
        mk("Tiny World", "2020", Status::Fallback, "Aucun logo « fr » — logo anglais disponible", "TMDB", false),
        mk("Re:ZERO -Starting Life in Another World-", "2016", Status::Fallback, "Logo trouvé via AniList > TMDB #65942", "AniList > TMDB #65942", true),
        mk("Frieren", "2023", Status::Fallback, "Logo trouvé via Fanart.tv", "Fanart.tv", true),
        mk("Dark", "2017", Status::HasLogo, "Logo déjà présent dans Plex", "", false),
        mk("Arcane", "2021", Status::HasLogo, "Logo déjà présent dans Plex", "", false),
        mk("Planet Earth", "2006", Status::Done, "Logo appliqué dans Plex", "TMDB", false),
        mk("Tout Mini", "2020", Status::Localized, "Un logo « fr » existe sur TMDB, mais Plex ne l'a pas pris", "", false),
        mk("Série sans logo", "2019", Status::NoneAnywhere, "Aucun logo trouvé nulle part", "", false),
    ]
}

fn demo_logs() -> Vec<LogEntry> {
    let l = |t: &str, k: &'static str, ok: bool, m: &str| LogEntry { t: t.into(), kind: k, ok, msg: m.into() };
    vec![
        l("21:04:11", "Plex", true, "GET /library/sections > 200 (42 ms)"),
        l("21:04:12", "Plex", true, "GET /library/sections/2/all > 200 (610 ms)"),
        l("21:04:12", "TMDB", true, "GET /tv/94605/images?include_image_language=fr,en,null > 200 (118 ms)"),
        l("21:04:12", "Title", true, "Tiny World : 0 fr · 3 en · 0 neutre(s)"),
        l("21:04:13", "TMDB", true, "GET /tv/65942/images?include_image_language=fr,en,null > 200 (96 ms)"),
        l("21:04:13", "AniList", true, "« Frieren » > AniList #154587 · Frieren: Beyond Journey's End"),
        l("21:04:14", "Fanart", true, "GET /v3/tv/424536 > 200 (231 ms)"),
        l("21:04:14", "TMDB", false, "GET /tv/999999/images?include_image_language=fr,en,null > HTTP 404"),
        l("21:04:15", "Webhook", true, "Sonarr (192.168.0.20) : Download Dungeon Meshi"),
        l("21:04:15", "Monitoring", true, "Analyse programmée dans 60 s"),
    ]
}

impl App {
    fn new(cc: &eframe::CreationContext, shot: Option<String>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let mut st = (*cc.egui_ctx.style()).clone();
        let v = &mut st.visuals;
        *v = egui::Visuals::dark();
        v.panel_fill = BG;
        v.window_fill = PANEL;
        v.extreme_bg_color = Color32::from_rgb(16, 17, 20);
        v.selection.bg_fill = ORANGE.gamma_multiply(0.5);
        v.hyperlink_color = ORANGE;
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.noninteractive] {
            w.corner_radius = 7.0.into();
        }
        v.widgets.inactive.bg_fill = Color32::from_rgb(52, 57, 67);
        v.widgets.inactive.weak_bg_fill = Color32::from_rgb(52, 57, 67);
        v.widgets.hovered.weak_bg_fill = Color32::from_rgb(68, 74, 87);
        v.widgets.hovered.bg_fill = Color32::from_rgb(68, 74, 87);
        st.spacing.item_spacing = vec2(8.0, 7.0);
        st.spacing.button_padding = vec2(10.0, 5.0);
        cc.egui_ctx.set_style(st);

        let (tx, rx) = channel();
        let demo = shot.is_some();
        let mut a = App {
            cfg: if demo { Cfg::default() } else { Cfg::load() },
            tab: Tab::Titres,
            settings_tab: 0,
            libs: vec![],
            lib_sel: 0,
            items: vec![],
            filter: None,
            log: if en() { "Fill in Plex and TMDB, then load the libraries." } else { "Renseignez Plex et TMDB, puis chargez les bibliothèques." }.into(),
            busy: false,
            scanning: false,
            progress: (0, 0, String::new()),
            cancel: Arc::new(AtomicBool::new(false)),
            logs: vec![],
            log_filter: 0,
            log_follow: true,
            tmdb_calls: 0,
            cache_hits: 0,
            tests: Default::default(),
            log_errors: 0,
            mon_on: false,
            mon_stop: Arc::new(AtomicBool::new(false)),
            mon_kick: Arc::new(AtomicU64::new(0)),
            mon_libs: vec![],
            mon_items: vec![],
            mon_state: "Stopped".into(),
            tx,
            rx,
            shot,
            frames: 0,
        };
        if demo {
            a.libs = vec![("1".into(), "Séries TV".into())];
            a.mon_libs = vec![true];
            a.items = demo_items();
            a.logs = demo_logs();
            a.tmdb_calls = 3;
            a.cache_hits = 5;
            for (k, ok, m) in [("plex", true, "Connecté · version 1.41"), ("tmdb", true, "Clé valide"), ("shoko", true, "Connecté"), ("sonarr", true, "Sonarr 4.0.9"), ("radarr", false, "HTTP 401")] {
                a.tests.insert(k.into(), (Some(ok), m.into()));
            }
            a.log = "Mode démonstration : 8 titres analysés.".into();
            let mut it = demo_items()[2].clone();
            it.title = "Dungeon Meshi".into();
            it.note = "Appliqué automatiquement (Fanart.tv)".into();
            it.status = Status::Done;
            a.mon_items.push(("21:05:16".into(), it));
            a.mon_state = "Actif — dernière vérification 21:05:16".into();
            a.mon_on = true;
            let args: Vec<String> = std::env::args().collect();
            if args.iter().any(|x| x == "--tab-logs") { a.tab = Tab::Logs }
            if args.iter().any(|x| x == "--tab-mon") { a.tab = Tab::Surveillance }
            if args.iter().any(|x| x == "--tab-settings") { a.tab = Tab::Settings }
            if args.iter().any(|x| x == "--connectors") { a.tab = Tab::Settings; a.settings_tab = 1 }
            if args.iter().any(|x| x == "--en") { a.cfg.ui_lang = "en".into() }
        }
        a
    }

    fn env(&self, ctx: &egui::Context) -> Env {
        let c = ctx.clone();
        Env { tx: self.tx.clone(), repaint: Arc::new(move || c.request_repaint()), cfg: self.cfg.clone() }
    }

    fn apply(&mut self, ctx: &egui::Context, ids: Vec<String>) {
        let jobs: Vec<(String, String)> = self.items.iter().filter(|i| ids.contains(&i.id) && !i.full_url.is_empty()).map(|i| (i.id.clone(), i.full_url.clone())).collect();
        if jobs.is_empty() {
            return;
        }
        self.busy = true;
        let env = self.env(ctx);
        std::thread::spawn(move || apply_many(env, jobs));
    }

    fn handle(&mut self, m: Msg) {
        match m {
            Msg::Libraries(l) => {
                self.log = if en() { format!("Connected: {} library(ies) found.", l.len()) } else { format!("Connecté : {} bibliothèque(s) trouvée(s).", l.len()) };
                self.mon_libs = vec![true; l.len()];
                self.libs = l;
                self.lib_sel = 0;
                self.busy = false;
            }
            Msg::Item(i) => self.items.push(i),
            Msg::ScanStart(n) => {
                self.progress = (0, n, String::new());
                self.scanning = true;
            }
            Msg::Progress(d, n, t) => self.progress = (d, n, t),
            Msg::ScanDone => {
                self.items.sort_by_key(|i| i.title.to_lowercase());
                self.log = if en() { format!("{} titles analyzed.", self.items.len()) } else { format!("{} titres analysés.", self.items.len()) };
                self.scanning = false;
                self.busy = false;
            }
            Msg::Applied(id, s, n) => {
                for i in self.items.iter_mut().filter(|i| i.id == id) {
                    i.status = s;
                    i.note = n.clone();
                }
            }
            Msg::Log(e) => {
                if e.kind == "TMDB" {
                    self.tmdb_calls += 1
                }
                if e.kind == "Cache" {
                    self.cache_hits += 1
                }
                if !e.ok {
                    self.log_errors += 1
                }
                self.logs.push(e);
                if self.logs.len() > 5000 {
                    self.logs.drain(0..500);
                }
            }
            Msg::Monitor(t, i) => {
                self.mon_items.insert(0, (t, i));
                self.mon_items.truncate(200);
            }
            Msg::MonState(s) => {
                self.mon_on = !s.starts_with("Stopped");
                self.mon_state = s
            }
            Msg::Fail(e) => {
                self.log = e;
                self.busy = false;
                self.scanning = false;
            }
            Msg::Idle => self.busy = false,
            Msg::Test(k, ok, m) => {
                self.tests.insert(k, (Some(ok), m));
            }
        }
    }
}

fn status_style(s: Status) -> (Color32, &'static str, &'static str, &'static str) {
    match s {
        Status::HasLogo => (GREEN, t("OK"), "icon_check.svg", icons::CHECK),
        Status::Fallback => (ORANGE, t("À corriger"), "icon_warn.svg", icons::WARN),
        Status::Localized => (BLUE, t("Logo dispo"), "icon_info.svg", icons::INFO),
        Status::NoneAnywhere => (TXT2, t("Aucun"), "icon_ban.svg", icons::BAN),
        Status::Done => (GREEN, t("Appliqué"), "icon_done.svg", icons::DONE),
        Status::Error => (RED, t("Erreur"), "icon_err.svg", icons::ERR),
        Status::Ignored => (TXT2, "Ignored", "icon_ban.svg", icons::BAN),
    }
}

fn icon(name: &'static str, svg: &'static str, size: f32, tint: Color32) -> Image<'static> {
    Image::from_bytes(format!("bytes://{name}"), svg.as_bytes()).fit_to_exact_size(vec2(size, size)).tint(tint)
}

fn lang_picker(ui: &mut egui::Ui, id: &str, cur: &mut String) {
    ui.push_id(id, |ui| {
        ui.menu_image_text_button(flag(&cur.clone(), 15.0), format!("{}  ({})", lang_name(cur), cur), |ui| {
            ui.set_min_width(200.0);
            for (code, name) in icons::LANGS {
                let b = egui::Button::image_and_text(flag(code, 15.0), format!("{name}  ({code})")).selected(*cur == *code).min_size(vec2(190.0, 24.0));
                if ui.add(b).clicked() {
                    *cur = code.to_string();
                    ui.close_menu();
                }
            }
        });
    });
}

fn flag(code: &str, h: f32) -> Image<'static> {
    let f: &'static str = icons::flag(code);
    Image::from_bytes(format!("bytes://flag_{code}.svg"), f.as_bytes()).fit_to_exact_size(vec2(h * 1.5, h)).corner_radius(3.0)
}

fn primary(ui: &mut egui::Ui, svg: Option<(&'static str, &'static str)>, text: &str, enabled: bool) -> bool {
    let txt = RichText::new(text).strong().color(Color32::from_rgb(25, 20, 8));
    let b = match svg {
        Some((n, s)) => egui::Button::image_and_text(icon(n, s, 15.0, Color32::from_rgb(25, 20, 8)), txt),
        None => egui::Button::new(txt),
    };
    ui.add_enabled(enabled, b.fill(ORANGE)).clicked()
}

fn secondary(ui: &mut egui::Ui, svg: Option<(&'static str, &'static str)>, text: &str, enabled: bool) -> bool {
    let b = match svg {
        Some((n, s)) => egui::Button::image_and_text(icon(n, s, 15.0, Color32::WHITE), text),
        None => egui::Button::new(text),
    };
    ui.add_enabled(enabled, b).clicked()
}

fn chip(ui: &mut egui::Ui, text: impl Into<String>, col: Color32) {
    egui::Frame::new().fill(col.gamma_multiply(0.22)).corner_radius(10.0).inner_margin(egui::Margin::symmetric(7, 1)).show(ui, |ui| {
        ui.label(RichText::new(text.into()).size(11.5).color(col));
    });
}

fn section(ui: &mut egui::Ui, t: &str) {
    ui.add_space(4.0);
    ui.label(RichText::new(t.to_uppercase()).size(11.0).strong().color(TXT2));
}

/// Une ligne de titre ; renvoie true si « Appliquer » est cliqué.
fn item_row(ui: &mut egui::Ui, it: &Item, busy: bool, time: Option<&str>) -> bool {
    let (col, label, n, svg) = status_style(it.status);
    let mut clicked = false;
    egui::Frame::new().fill(CARD).corner_radius(9.0).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height(44.0);
        ui.horizontal(|ui| {
            ui.add(icon(n, svg, 22.0, col));
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    if let Some(t) = time {
                        ui.label(RichText::new(t).monospace().color(TXT2));
                    }
                    ui.label(RichText::new(&it.title).strong().size(15.0).color(Color32::WHITE));
                    if !it.year.is_empty() {
                        ui.label(RichText::new(&it.year).color(TXT2));
                    }
                    chip(ui, label, col);
                    if it.anime {
                        chip(ui, "ANIME", Color32::from_rgb(200, 120, 230));
                    }
                    if !it.source.is_empty() && it.status != Status::Done {
                        chip(ui, &it.source, TXT2);
                    }
                });
                ui.label(RichText::new(tr_dyn(&it.note)).size(12.5).color(TXT2));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if it.status == Status::Fallback && secondary(ui, Some(("icon_apply.svg", icons::APPLY)), t("Appliquer"), !busy) {
                    clicked = true;
                }
                if !it.preview.is_empty() {
                    egui::Frame::new().fill(Color32::from_rgb(70, 74, 84)).corner_radius(5.0).inner_margin(3.0).show(ui, |ui| {
                        ui.add(Image::new(it.preview.clone()).fit_to_exact_size(vec2(120.0, 34.0)).show_loading_spinner(false));
                    });
                }
            });
        });
    });
    clicked
}

impl eframe::App for App {
    fn on_exit(&mut self, _g: Option<&eframe::glow::Context>) {
        if self.shot.is_none() {
            self.cfg.save();
        }
    }

    fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
        EN.store(self.cfg.ui_lang == "en", Ordering::Relaxed);
        while let Ok(m) = self.rx.try_recv() {
            self.handle(m);
        }
        let dark = Color32::from_rgb(17, 18, 21);

        egui::TopBottomPanel::top("top").frame(egui::Frame::new().fill(dark).inner_margin(egui::Margin::symmetric(16, 10))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(Image::from_bytes("bytes://applogo.svg", icons::APP_LOGO.as_bytes()).fit_to_exact_size(vec2(34.0, 34.0)));
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        ui.label(RichText::new(t("ClearLogo")).size(20.0).strong().color(Color32::WHITE));
                        ui.label(RichText::new(t("Fallback")).size(20.0).strong().color(ORANGE));
                    });
                    ui.label(RichText::new(t("Une langue de secours plutôt que pas de logo du tout")).size(12.0).color(TXT2));
                });
                ui.add_space(24.0);
                for (t, name, svg, label) in [
                    (Tab::Titres, "tab_grid.svg", icons::GRID, t("Titres")),
                    (Tab::Logs, "tab_list.svg", icons::LIST, t("Logs")),
                    (Tab::Surveillance, "tab_radar.svg", icons::RADAR, t("Surveillance")),
                    (Tab::Settings, "tab_cfg.svg", icons::SETTINGS, t("Paramètres")),
                ] {
                    let sel = self.tab == t;
                    let col = if sel { ORANGE } else { Color32::from_rgb(200, 204, 212) };
                    let b = egui::Button::image_and_text(icon(name, svg, 16.0, col), RichText::new(label).color(col).strong())
                        .fill(if sel { ORANGE.gamma_multiply(0.16) } else { Color32::TRANSPARENT })
                        .stroke(egui::Stroke::NONE);
                    if ui.add(b).clicked() {
                        self.tab = t;
                    }
                }
                if self.mon_on {
                    chip(ui, t("Surveillance active"), GREEN);
                }
            });
        });

        egui::TopBottomPanel::bottom("bot").frame(egui::Frame::new().fill(dark).inner_margin(egui::Margin::symmetric(16, 7))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                if self.busy || self.scanning {
                    ui.spinner();
                }
                ui.label(RichText::new(tr_dyn(&self.log)).color(TXT2));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(if en() { format!("{} TMDB calls · {} from cache · {} error(s)", self.tmdb_calls, self.cache_hits, self.log_errors) } else { format!("{} appels TMDB · {} depuis le cache · {} erreur(s)", self.tmdb_calls, self.cache_hits, self.log_errors) }).size(12.0).color(TXT2));
                });
            });
        });

        egui::SidePanel::left("side").exact_width(290.0).frame(egui::Frame::new().fill(PANEL).inner_margin(16.0)).show(ctx, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            if self.cfg.token.is_empty() || self.cfg.tmdb_key.is_empty() {
                egui::Frame::new().fill(ORANGE.gamma_multiply(0.15)).corner_radius(8.0).inner_margin(9.0).show(ui, |ui| {
                    ui.label(RichText::new(t("Renseignez d'abord Plex et TMDB dans l'onglet Paramètres.")).size(12.5).color(ORANGE));
                });
            }
            section(ui, t("Langue de la bibliothèque"));
            lang_picker(ui, "l1", &mut self.cfg.lang);
            section(ui, t("Langue de secours"));
            lang_picker(ui, "l2", &mut self.cfg.fallback_lang);
            section(ui, t("Si rien n'est disponible"));
            ui.radio_value(&mut self.cfg.original, false, t("Laisser sans logo"));
            ui.radio_value(&mut self.cfg.original, true, t("Prendre la langue originale"));
            ui.checkbox(&mut self.cfg.accept_neutral, t("Accepter les logos sans langue"));
            ui.checkbox(&mut self.cfg.prefer_fallback, t("Préférer la langue de secours même si un logo existe dans la langue de la bibliothèque"));
            ui.add_space(6.0);
            if primary(ui, Some(("icon_plug.svg", icons::PLUG)), t("Charger les bibliothèques"), !self.busy) {
                self.cfg.save();
                self.busy = true;
                let env = self.env(ctx);
                std::thread::spawn(move || list_libraries(&env));
            }
            ui.add_space(8.0);
            section(ui, t("Bibliothèque"));
            egui::ComboBox::from_id_salt("lib")
                .width(250.0)
                .selected_text(self.libs.get(self.lib_sel).map(|l| l.1.clone()).unwrap_or("—".into()))
                .show_ui(ui, |ui| {
                    for (i, l) in self.libs.iter().enumerate() {
                        ui.selectable_value(&mut self.lib_sel, i, &l.1);
                    }
                });
            ui.checkbox(&mut self.cfg.force, t("Réanalyser aussi les titres qui ont déjà un logo"));
            if self.cfg.force {
                ui.label(RichText::new(t("Attention : les logos choisis à la main dans Plex peuvent être remplacés.")).size(12.0).color(ORANGE));
            }
            ui.horizontal(|ui| {
                if primary(ui, Some(("icon_search.svg", icons::SEARCH)), t("Analyser"), !self.busy && !self.libs.is_empty()) {
                    self.cfg.save();
                    self.busy = true;
                    self.items.clear();
                    self.cancel.store(false, Ordering::SeqCst);
                    let env = self.env(ctx);
                    let (lib, c) = (self.libs[self.lib_sel].0.clone(), self.cancel.clone());
                    std::thread::spawn(move || scan(env, lib, c));
                }
                if secondary(ui, Some(("icon_stop.svg", icons::STOP)), t("Stop"), self.scanning) {
                    self.cancel.store(true, Ordering::SeqCst);
                }
            });
            ui.add_space(12.0);
            egui::Frame::new().fill(CARD).corner_radius(9.0).inner_margin(10.0).show(ui, |ui| {
                ui.label(RichText::new(t("Règle appliquée")).strong());
                ui.label(RichText::new(t("Si TMDB n'a aucun logo dans la langue de la bibliothèque, le meilleur logo de la langue de secours (puis sans langue, puis langue originale selon vos choix) est envoyé à Plex. Pour les animes, des sources en plus sont consultées (onglet Paramètres).")).size(12.5).color(TXT2));
            });
        });

        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(16.0)).show(ctx, |ui| match self.tab {
            Tab::Titres => self.tab_titres(ui, ctx),
            Tab::Logs => self.tab_logs(ui),
            Tab::Surveillance => self.tab_monitor(ui, ctx),
            Tab::Settings => self.tab_settings(ui, ctx),
        });

        // drapeau sur le bouton de langue (dessiné après coup)
        if let Some(path) = self.shot.clone() {
            self.frames += 1;
            ctx.request_repaint();
            if self.frames == 120 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            }
            let img = ctx.input(|i| i.events.iter().find_map(|e| if let egui::Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None }));
            if let Some(img) = img {
                let (w, h) = (img.width() as u32, img.height() as u32);
                let raw: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
                if let Some(b) = image::RgbaImage::from_raw(w, h, raw) {
                    let _ = b.save(&path);
                }
                std::process::exit(0);
            }
            if self.frames > 600 {
                std::process::exit(1);
            }
        }
    }
}

impl App {
    fn tab_titres(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let items_ref = &self.items;
        let count = |s: Status| items_ref.iter().filter(|i| i.status == s).count();
        let counts: Vec<usize> = [Status::Fallback, Status::HasLogo, Status::Localized, Status::NoneAnywhere, Status::Done, Status::Error].iter().map(|s| count(*s)).collect();
        let fb: Vec<String> = self.items.iter().filter(|i| i.status == Status::Fallback).map(|i| i.id.clone()).collect();
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{} ({})", t("Titres"), self.items.len())).size(20.0).strong().color(Color32::WHITE));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if primary(ui, Some(("icon_apply.svg", icons::APPLY)), &format!("{} ({})", if en() { "Apply all" } else { "Tout appliquer" }, fb.len()), !self.busy && !fb.is_empty() && self.shot.is_none()) {
                    self.apply(ctx, fb.clone());
                }
            });
        });
        ui.horizontal(|ui| {
            let mut f = self.filter;
            if ui.selectable_label(f.is_none(), t("Tous")).clicked() {
                f = None;
            }
            for (k, (s, n)) in [(Status::Fallback, t("À corriger")), (Status::HasLogo, "OK"), (Status::Localized, t("Logo dispo")), (Status::NoneAnywhere, t("Aucun")), (Status::Done, t("Appliqués")), (Status::Error, t("Erreurs"))].into_iter().enumerate() {
                if ui.selectable_label(f == Some(s), format!("{n} · {}", counts[k])).clicked() {
                    f = if f == Some(s) { None } else { Some(s) };
                }
            }
            self.filter = f;
        });
        if self.scanning {
            let (d, n, t) = &self.progress;
            ui.add(egui::ProgressBar::new(*d as f32 / (*n).max(1) as f32).text(format!("{d}/{n} · {t}")).fill(ORANGE).desired_height(18.0));
        }
        ui.add_space(4.0);
        if self.items.is_empty() {
            ui.add_space(40.0);
            ui.vertical_centered(|ui| {
                ui.add(Image::from_bytes("bytes://applogo.svg", icons::APP_LOGO.as_bytes()).fit_to_exact_size(vec2(64.0, 64.0)).tint(Color32::from_white_alpha(70)));
                ui.label(RichText::new(t("Connectez-vous, choisissez une bibliothèque, puis cliquez sur Analyser.")).color(TXT2));
            });
            return;
        }
        let idx: Vec<usize> = self.items.iter().enumerate().filter(|(_, i)| self.filter.map_or(true, |f| i.status == f)).map(|(k, _)| k).collect();
        let mut clicked = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, 62.0, idx.len(), |ui, range| {
            for k in range {
                let it = &self.items[idx[k]];
                if item_row(ui, it, self.busy, None) {
                    clicked = Some(it.id.clone());
                }
            }
        });
        if let Some(id) = clicked {
            self.apply(ctx, vec![id]);
        }
    }

    fn tab_logs(&mut self, ui: &mut egui::Ui) {
        let kinds = ["Tous", "TMDB", "Cache", "Plex", "Title", "Sonarr", "Radarr", "AniList", "Fanart", "Shoko", "Webhook", "Monitoring", "Erreurs"];
        let err_i = kinds.len() - 1;
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("Journal en direct")).size(20.0).strong().color(Color32::WHITE));
            chip(ui, format!("{} {}", self.tmdb_calls, if en() { "TMDB calls" } else { "appels TMDB" }), BLUE);
            chip(ui, format!("{} {}", self.log_errors, if en() { "error(s)" } else { "erreur(s)" }), if self.log_errors > 0 { RED } else { GREEN });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if secondary(ui, None, t("Effacer"), true) {
                    self.logs.clear();
                    self.tmdb_calls = 0;
                    self.log_errors = 0;
                }
                ui.checkbox(&mut self.log_follow, t("Suivre"));
                egui::ComboBox::from_id_salt("lf").selected_text(t(kinds[self.log_filter])).show_ui(ui, |ui| {
                    for (i, k) in kinds.iter().enumerate() {
                        ui.selectable_value(&mut self.log_filter, i, t(*k));
                    }
                });
            });
        });
        ui.add_space(4.0);
        let f = self.log_filter;
        let idx: Vec<usize> = self.logs.iter().enumerate().filter(|(_, l)| f == 0 || (f == err_i && !l.ok) || (f < err_i && l.kind == kinds[f])).map(|(i, _)| i).collect();
        egui::Frame::new().fill(Color32::from_rgb(15, 16, 19)).corner_radius(9.0).inner_margin(10.0).show(ui, |ui| {
            let h = ui.available_height();
            egui::ScrollArea::vertical().auto_shrink([false, false]).max_height(h).stick_to_bottom(self.log_follow).show_rows(ui, 18.0, idx.len(), |ui, range| {
                for k in range {
                    let l = &self.logs[idx[k]];
                    let col = match l.kind {
                        "TMDB" => BLUE,
                        "Plex" => ORANGE,
                        "AniList" | "Fanart" | "Shoko" => Color32::from_rgb(200, 120, 230),
                        "Webhook" | "Monitoring" | "Cache" => GREEN,
                        "Sonarr" | "Radarr" => Color32::from_rgb(90, 200, 210),
                        _ => TXT2,
                    };
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.label(RichText::new(&l.t).monospace().size(12.5).color(TXT2));
                        ui.label(RichText::new(format!("{:<12}", l.kind)).monospace().size(12.5).strong().color(col));
                        ui.label(RichText::new(&l.msg).monospace().size(12.5).color(if l.ok { Color32::from_rgb(215, 218, 225) } else { RED }));
                    });
                }
            });
        });
    }

    fn tab_monitor(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("Surveillance des ajouts")).size(20.0).strong().color(Color32::WHITE));
            chip(ui, tr_dyn(&self.mon_state), if self.mon_on { GREEN } else { TXT2 });
        });
        ui.label(RichText::new(t("Détecte les nouveaux titres ajoutés à Plex (vérification régulière, ou tout de suite quand Sonarr / Radarr préviennent) et applique le logo de secours.")).color(TXT2));
        ui.add_space(6.0);
        egui::Frame::new().fill(PANEL).corner_radius(9.0).inner_margin(12.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(if en() { format!("Check every {} min · webhook on port {} · delay {} s (settings in the Settings tab)", self.cfg.interval_min, self.cfg.port, self.cfg.delay_s) } else { format!("Vérification toutes les {} min · webhook sur le port {} · délai {} s (réglages dans Paramètres)", self.cfg.interval_min, self.cfg.port, self.cfg.delay_s) }).size(12.5).color(TXT2));
            ui.checkbox(&mut self.cfg.auto_apply, t("Appliquer automatiquement le logo de secours"));
            ui.horizontal_wrapped(|ui| {
                ui.label(t("Bibliothèques :"));
                for (i, l) in self.libs.iter().enumerate() {
                    if let Some(b) = self.mon_libs.get_mut(i) {
                        ui.checkbox(b, &l.1);
                    }
                }
            });
            ui.horizontal(|ui| {
                if !self.mon_on {
                    if primary(ui, Some(("icon_play.svg", icons::PLAY)), t("Démarrer la surveillance"), !self.libs.is_empty()) {
                        self.cfg.save();
                        self.mon_stop = Arc::new(AtomicBool::new(false));
                        self.mon_kick = Arc::new(AtomicU64::new(0));
                        self.mon_on = true;
                        self.mon_state = "Démarrage…".into();
                        let libs: Vec<String> = self.libs.iter().zip(&self.mon_libs).filter(|(_, b)| **b).map(|(l, _)| l.0.clone()).collect();
                        let env = self.env(ctx);
                        let (s, k) = (self.mon_stop.clone(), self.mon_kick.clone());
                        std::thread::spawn(move || monitor(env, libs, s, k));
                    }
                } else if secondary(ui, Some(("icon_stop.svg", icons::STOP)), t("Arrêter"), true) {
                    self.mon_stop.store(true, Ordering::SeqCst);
                }
            });
        });
        ui.add_space(6.0);
        egui::Frame::new().fill(PANEL).corner_radius(9.0).inner_margin(12.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(t("Brancher Sonarr / Radarr (facultatif)")).strong());
            ui.label(RichText::new(if en() { format!("Settings › Connect › + › Webhook · URL: http://THIS-COMPUTER-ADDRESS:{}/ · POST method · tick “On Import”, “On Upgrade” and “Series/Movie Added”.", self.cfg.port) } else { format!("Réglages › Connexion › + › Webhook · URL : http://ADRESSE-DE-CET-ORDINATEUR:{}/ · méthode POST · cocher « À l'import », « Mise à niveau » et « Série/Film ajouté ».", self.cfg.port) }).size(12.5).color(TXT2));
        });
        ui.add_space(6.0);
        ui.label(RichText::new(format!("{} ({})", if en() { "Detected titles" } else { "Titres détectés" }, self.mon_items.len())).strong().size(15.0));
        if self.mon_items.is_empty() {
            ui.label(RichText::new(t("Rien de détecté pour l'instant.")).color(TXT2));
        }
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            for (t, it) in &self.mon_items {
                item_row(ui, it, true, Some(t));
            }
        });
    }

    fn tab_settings(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.label(RichText::new(t("Paramètres")).size(20.0).strong().color(Color32::WHITE));
        ui.label(RichText::new(t("Tous les services au même endroit. Les images déjà en cache chez Sonarr / Radarr et les réponses TMDB déjà reçues sont utilisées avant tout nouvel appel externe.")).color(TXT2));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            for (i, l) in [t("Général"), t("Connecteurs")].into_iter().enumerate() {
                if ui.selectable_label(self.settings_tab == i as u8, RichText::new(l).strong()).clicked() {
                    self.settings_tab = i as u8;
                }
            }
        });
        ui.add_space(4.0);
        let sub = self.settings_tab;
        let tests = self.tests.clone();
        let mut test_req: Option<&'static str> = None;
        let mut hook_req: Option<bool> = None;
        let mut save = false;
        let cfg = &mut self.cfg;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let mut card = |ui: &mut egui::Ui, id: &'static str, title: &str, desc: &str, can_test: bool, body: &mut dyn FnMut(&mut egui::Ui, &mut Option<bool>)| {
                egui::Frame::new().fill(PANEL).corner_radius(9.0).inner_margin(12.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (col, txt) = match tests.get(id) {
                            Some((Some(true), m)) => (GREEN, m.clone()),
                            Some((Some(false), m)) => (RED, m.clone()),
                            Some((None, m)) => (ORANGE, m.clone()),
                            None => (TXT2, t("Non testé").to_string()),
                        };
                        if can_test {
                            let (r, _) = ui.allocate_exact_size(vec2(10.0, 10.0), egui::Sense::hover());
                            ui.painter().circle_filled(r.center(), 5.0, col);
                        }
                        ui.label(RichText::new(title).strong().size(15.0));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if can_test && secondary(ui, None, t("Tester"), true) {
                                test_req = Some(id);
                            }
                            if can_test {
                                ui.label(RichText::new(txt).size(12.5).color(col));
                            }
                        });
                    });
                    ui.label(RichText::new(desc).size(12.5).color(TXT2));
                    body(ui, &mut hook_req);
                });
                ui.add_space(4.0);
            };
            let field = |ui: &mut egui::Ui, label: &str, v: &mut String, pw: bool| {
                ui.label(label);
                ui.add(egui::TextEdit::singleline(v).password(pw).desired_width(380.0));
                ui.end_row();
            };
            if sub == 1 {
            card(ui, "plex", t("Plex"), t("Votre serveur Plex et son jeton (X-Plex-Token)."), true, &mut |ui, _| {
                egui::Grid::new("g_plex").num_columns(2).show(ui, |ui| {
                    field(ui, t("Adresse"), &mut cfg.plex_url, false);
                    field(ui, t("Jeton"), &mut cfg.token, true);
                });
            });
            card(ui, "tmdb", t("TMDB"), t("Clé API (v3) ou jeton d'accès (v4, commence par eyJ), depuis themoviedb.org/settings/api."), true, &mut |ui, _| {
                egui::Grid::new("g_tmdb").num_columns(2).show(ui, |ui| {
                    field(ui, t("Clé ou jeton"), &mut cfg.tmdb_key, true);
                });
            });
            card(ui, "sonarr", t("Sonarr"), t("Séries : fournit ses logos déjà en cache et l'identifiant TMDB, et prévient dès qu'un épisode est importé."), true, &mut |ui, hook| {
                egui::Grid::new("g_sonarr").num_columns(2).show(ui, |ui| {
                    field(ui, t("Adresse (ex. http://192.168.1.10:8989)"), &mut cfg.sonarr_url, false);
                    field(ui, t("Clé API"), &mut cfg.sonarr_key, true);
                });
                if secondary(ui, Some(("icon_plug.svg", icons::PLUG)), t("Créer le webhook dans Sonarr"), true) {
                    *hook = Some(false);
                }
            });
            card(ui, "radarr", t("Radarr"), t("Films : même principe que Sonarr."), true, &mut |ui, hook| {
                egui::Grid::new("g_radarr").num_columns(2).show(ui, |ui| {
                    field(ui, t("Adresse (ex. http://192.168.1.10:7878)"), &mut cfg.radarr_url, false);
                    field(ui, t("Clé API"), &mut cfg.radarr_key, true);
                });
                if secondary(ui, Some(("icon_plug.svg", icons::PLUG)), t("Créer le webhook dans Radarr"), true) {
                    *hook = Some(true);
                }
            });
            card(ui, "shoko", t("Shoko Server"), t("Animes : relie le titre à AniDB puis à son identifiant TMDB. Non testé sur un vrai serveur."), true, &mut |ui, _| {
                egui::Grid::new("g_shoko").num_columns(2).show(ui, |ui| {
                    field(ui, t("Adresse (ex. http://192.168.1.10:8111)"), &mut cfg.shoko_url, false);
                    field(ui, t("Clé API"), &mut cfg.shoko_key, true);
                });
            });
            card(ui, "fanart", t("Fanart.tv"), t("Banque de logos communautaire, riche pour les animes (clé gratuite)."), true, &mut |ui, _| {
                egui::Grid::new("g_fanart").num_columns(2).show(ui, |ui| {
                    field(ui, t("Clé API"), &mut cfg.fanart_key, true);
                });
            });
            card(ui, "anilist", t("AniList (sans clé)"), t("Confirme qu'un titre est un anime et donne ses noms alternatifs pour retrouver une fiche TMDB mieux fournie. N'héberge pas de logos."), true, &mut |ui, _| {
                ui.checkbox(&mut cfg.anime, t("Chercher aussi des logos pour les animes (Shoko, Fanart.tv, AniList)"));
            });
            }
            if sub == 0 {
            card(ui, "lang", t("Langue de l'application"), t("Choisissez la langue de l'interface. Les messages du journal et certaines notes restent en français."), false, &mut |ui, _| {
                ui.horizontal(|ui| {
                    for (code, name) in [("fr", "Français"), ("en", "English")] {
                        let b = egui::Button::image_and_text(flag(code, 15.0), name).selected(cfg.ui_lang == code).min_size(vec2(130.0, 26.0));
                        if ui.add(b).clicked() {
                            cfg.ui_lang = code.to_string();
                        }
                    }
                });
            });
            card(ui, "cache", t("Cache et priorités"), t("Ordre : logo déjà dans Plex, puis cache Sonarr / Radarr, puis réponses TMDB gardées localement, puis appels externes."), false, &mut |ui, _| {
                ui.checkbox(&mut cfg.servarr_cache, t("Préférer le logo en cache Sonarr / Radarr comme logo de secours (valable si la langue de secours est l'anglais)"));
                ui.horizontal(|ui| {
                    ui.label(t("Garder les réponses TMDB"));
                    ui.add(egui::DragValue::new(&mut cfg.cache_days).range(0..=90).suffix(if en() { " days" } else { " jours" }));
                    ui.label(RichText::new(t("(0 = toujours redemander)")).color(TXT2));
                });
            });
            card(ui, "net", t("Surveillance et webhook"), t("Adresses et ports utilisés pour suivre les nouveaux ajouts."), false, &mut |ui, _| {
                egui::Grid::new("g_net").num_columns(2).show(ui, |ui| {
                    field(ui, t("Adresse de cette application, vue par Sonarr/Radarr"), &mut cfg.public_url, false);
                    field(ui, t("Secret du webhook (facultatif)"), &mut cfg.webhook_secret, true);
                    ui.label(t("Port d'écoute du webhook"));
                    ui.add(egui::DragValue::new(&mut cfg.port).range(1024..=65535));
                    ui.end_row();
                    ui.label(t("Vérifier Plex toutes les"));
                    ui.add(egui::DragValue::new(&mut cfg.interval_min).range(1..=1440).suffix(" min"));
                    ui.end_row();
                    ui.label(t("Délai après un import"));
                    ui.add(egui::DragValue::new(&mut cfg.delay_s).range(0..=900).suffix(" s"));
                    ui.end_row();
                });
            });
            card(ui, "store", t("Stockage"), t("Où sont rangés vos données sur cet ordinateur."), false, &mut |ui, _| {
                match data_dir() {
                    Some(d) => {
                        for (l, f) in [(t("Réglages"), "config.json"), (t("Cache TMDB"), "tmdb-cache.json"), (t("Journal (conservé, 5 Mo max.)"), "journal.log")] {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("{l} :")).color(TXT2));
                                ui.label(RichText::new(d.join(f).display().to_string()).monospace().size(12.0));
                            });
                        }
                        if secondary(ui, None, t("Ouvrir le dossier"), true) {
                            let opener = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
                            let _ = std::process::Command::new(opener).arg(&d).spawn();
                        }
                    }
                    None => {
                        ui.label(t("Dossier introuvable."));
                    }
                }
                ui.label(RichText::new(t("L'onglet Logs montre les 5 000 dernières lignes de cette session ; le fichier journal garde l'historique. Les clés sont masquées dans le journal mais enregistrées en clair dans les réglages.")).size(12.0).color(TXT2));
            });
            }
            ui.horizontal(|ui| {
                if primary(ui, None, t("Enregistrer"), true) {
                    save = true;
                }
                ui.label(RichText::new(t("Les réglages sont aussi enregistrés au lancement d'une analyse et à la fermeture.")).size(12.0).color(TXT2));
            });
        });
        if save {
            self.cfg.save();
            self.log = if en() { "Settings saved." } else { "Paramètres enregistrés." }.into();
        }
        if let Some(id) = test_req {
            self.cfg.save();
            self.tests.insert(id.to_string(), (None, t("Test en cours…").into()));
            let env = self.env(ctx);
            std::thread::spawn(move || {
                let (ok, m) = test_service(&env, id);
                env.send(Msg::Test(id.to_string(), ok, m));
            });
        }
        if let Some(radarr) = hook_req {
            let id = if radarr { "radarr" } else { "sonarr" };
            self.cfg.save();
            self.tests.insert(id.to_string(), (None, t("Création du webhook…").into()));
            let env = self.env(ctx);
            std::thread::spawn(move || {
                let (ok, m) = match register_webhook(&env, radarr) {
                    Ok(m) => (true, m),
                    Err(e) => (false, e),
                };
                env.send(Msg::Test(id.to_string(), ok, m));
            });
        }
    }
}

pub fn run() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let shot = args.iter().position(|a| a == "--screenshot").and_then(|i| args.get(i + 1).cloned());
    let mut vp = egui::ViewportBuilder::default().with_inner_size([1200.0, 760.0]).with_title("ClearLogo Fallback");
    if shot.is_some() {
        vp = vp.with_active(false);
        #[cfg(windows)]
        {
            vp = vp.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }
    let opts = eframe::NativeOptions { viewport: vp, ..Default::default() };
    eframe::run_native("ClearLogo Fallback", opts, Box::new(move |cc| Ok(Box::new(App::new(cc, shot)))))
}
