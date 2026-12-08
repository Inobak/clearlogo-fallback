// Petites icônes SVG (blanches, teintées à l'affichage) et drapeaux.
macro_rules! ic { ($b:expr) => { concat!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">"##, $b, "</svg>") }; }

pub const CHECK: &str = ic!(r#"<circle cx="12" cy="12" r="9.5"/><path d="M7.5 12.5l3 3 6-6.5"/>"#);
pub const WARN: &str = ic!(r#"<path d="M12 3.5L22 20.5H2z"/><path d="M12 10v5M12 17.8v.2"/>"#);
pub const BAN: &str = ic!(r#"<circle cx="12" cy="12" r="9.5"/><path d="M5.5 5.5l13 13"/>"#);
pub const ERR: &str = ic!(r#"<circle cx="12" cy="12" r="9.5"/><path d="M9 9l6 6M15 9l-6 6"/>"#);
pub const DONE: &str = ic!(r#"<path d="M2.5 13l4.5 4.5L14 8"/><path d="M11 16l1.5 1.5L21 7.5"/>"#);
pub const INFO: &str = ic!(r#"<circle cx="12" cy="12" r="9.5"/><path d="M12 11v6M12 7.2v.2"/>"#);
pub const APPLY: &str = ic!(r#"<path d="M12 4v11M7 11l5 5 5-5M5 20h14"/>"#);
pub const GRID: &str = ic!(r#"<rect x="3.5" y="3.5" width="7" height="7" rx="1.5"/><rect x="13.5" y="3.5" width="7" height="7" rx="1.5"/><rect x="3.5" y="13.5" width="7" height="7" rx="1.5"/><rect x="13.5" y="13.5" width="7" height="7" rx="1.5"/>"#);
pub const LIST: &str = ic!(r#"<path d="M9 6h12M9 12h12M9 18h12M4 6h.1M4 12h.1M4 18h.1"/>"#);
pub const RADAR: &str = ic!(r#"<circle cx="12" cy="12" r="9.5"/><circle cx="12" cy="12" r="5"/><path d="M12 12l6-6"/>"#);
pub const SETTINGS: &str = ic!(r#"<path d="M4 7h9M19 7h1M4 17h1M11 17h9"/><circle cx="16" cy="7" r="2.5"/><circle cx="8" cy="17" r="2.5"/>"#);
#[allow(dead_code)]
pub const STAR: &str = ic!(r#"<path d="M12 3l2.6 5.6 6.1.7-4.5 4.2 1.2 6L12 16.5 6.6 19.5l1.2-6L3.3 9.3l6.1-.7z"/>"#);
pub const SEARCH: &str = ic!(r#"<circle cx="10.5" cy="10.5" r="6.5"/><path d="M15.5 15.5L21 21"/>"#);
pub const PLAY: &str = ic!(r#"<path d="M7 4.5l12 7.5-12 7.5z"/>"#);
pub const STOP: &str = ic!(r#"<rect x="6" y="6" width="12" height="12" rx="2"/>"#);
pub const PLUG: &str = ic!(r#"<path d="M9 3v5M15 3v5M6 8h12v3a6 6 0 0 1-12 0zM12 17v4"/>"#);

pub const APP_LOGO: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#F7BE3A"/><stop offset="1" stop-color="#D9690B"/></linearGradient></defs><rect width="64" height="64" rx="15" fill="url(#g)"/><rect x="10" y="17" width="44" height="30" rx="7" fill="none" stroke="#fff" stroke-width="4"/><path d="M19 40l7-11 5.5 8 4-5 7.5 8z" fill="#fff"/><circle cx="43" cy="26" r="3" fill="#fff"/></svg>"##;

macro_rules! fl { ($b:expr) => { concat!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 60 40">"#, $b, "</svg>") }; }

pub fn flag(code: &str) -> &'static str {
    match code {
        "fr" => fl!(r##"<rect width="20" height="40" fill="#0055A4"/><rect x="20" width="20" height="40" fill="#fff"/><rect x="40" width="20" height="40" fill="#EF4135"/>"##),
        "en" => fl!(r##"<rect width="60" height="40" fill="#012169"/><path d="M0 0L60 40M60 0L0 40" stroke="#fff" stroke-width="8"/><path d="M0 0L60 40M60 0L0 40" stroke="#C8102E" stroke-width="3"/><path d="M30 0V40M0 20H60" stroke="#fff" stroke-width="13"/><path d="M30 0V40M0 20H60" stroke="#C8102E" stroke-width="8"/>"##),
        "de" => fl!(r##"<rect width="60" height="14" fill="#000"/><rect y="13" width="60" height="14" fill="#DD0000"/><rect y="26" width="60" height="14" fill="#FFCE00"/>"##),
        "es" => fl!(r##"<rect width="60" height="40" fill="#AA151B"/><rect y="10" width="60" height="20" fill="#F1BF00"/>"##),
        "it" => fl!(r##"<rect width="20" height="40" fill="#009246"/><rect x="20" width="20" height="40" fill="#fff"/><rect x="40" width="20" height="40" fill="#CE2B37"/>"##),
        "pt" => fl!(r##"<rect width="24" height="40" fill="#006600"/><rect x="24" width="36" height="40" fill="#FF0000"/><circle cx="24" cy="20" r="8" fill="#FFCC00"/>"##),
        "nl" => fl!(r##"<rect width="60" height="14" fill="#AE1C28"/><rect y="13" width="60" height="14" fill="#fff"/><rect y="26" width="60" height="14" fill="#21468B"/>"##),
        "ja" => fl!(r##"<rect width="60" height="40" fill="#fff"/><circle cx="30" cy="20" r="12" fill="#BC002D"/>"##),
        "ko" => fl!(r##"<rect width="60" height="40" fill="#fff"/><circle cx="30" cy="20" r="11" fill="#CD2E3A"/><path d="M19 20a11 11 0 0 0 22 0z" fill="#0047A0"/>"##),
        "zh" => fl!(r##"<rect width="60" height="40" fill="#DE2910"/><circle cx="12" cy="11" r="5" fill="#FFDE00"/><circle cx="23" cy="5" r="1.8" fill="#FFDE00"/><circle cx="27" cy="11" r="1.8" fill="#FFDE00"/><circle cx="27" cy="18" r="1.8" fill="#FFDE00"/>"##),
        "ru" => fl!(r##"<rect width="60" height="14" fill="#fff"/><rect y="13" width="60" height="14" fill="#0039A6"/><rect y="26" width="60" height="14" fill="#D52B1E"/>"##),
        "pl" => fl!(r##"<rect width="60" height="20" fill="#fff"/><rect y="20" width="60" height="20" fill="#DC143C"/>"##),
        "sv" => fl!(r##"<rect width="60" height="40" fill="#006AA7"/><rect x="18" width="8" height="40" fill="#FECC00"/><rect y="16" width="60" height="8" fill="#FECC00"/>"##),
        "tr" => fl!(r##"<rect width="60" height="40" fill="#E30A17"/><circle cx="22" cy="20" r="10" fill="#fff"/><circle cx="25" cy="20" r="8" fill="#E30A17"/><circle cx="35" cy="20" r="3.5" fill="#fff"/>"##),
        "ar" => fl!(r##"<rect width="60" height="40" fill="#006C35"/><rect x="14" y="24" width="32" height="3" fill="#fff"/>"##),
        _ => fl!(r##"<rect width="60" height="40" fill="#555"/><circle cx="30" cy="20" r="10" fill="none" stroke="#aaa" stroke-width="3"/>"##),
    }
}

pub const LANGS: &[(&str, &str)] = &[
    ("fr", "Français"), ("en", "Anglais"), ("de", "Allemand"), ("es", "Espagnol"), ("it", "Italien"),
    ("pt", "Portugais"), ("nl", "Néerlandais"), ("ja", "Japonais"), ("ko", "Coréen"), ("zh", "Chinois"),
    ("ru", "Russe"), ("pl", "Polonais"), ("sv", "Suédois"), ("tr", "Turc"), ("ar", "Arabe"),
];
