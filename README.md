# ClearLogo Fallback

An English logo rather than no logo at all.

Plex fetches clearLogos from TMDB in the library language. For French (and other languages) they are poorly maintained: many titles have **no logo**, or a wrong one. ClearLogo Fallback scans your library, finds the affected titles and sends Plex the best logo available in another language.

![Titles](docs/titles.png)

*Current Plex logo on the left, the logo that would be applied on the right.*

## About this project

- 🤖 **100% vibe-coded** (with Claude). I'm fine with that, and the code is as readable as that implies.
- 🏠 Made for **my own setup** first, a very niche need: I couldn't find anything that did this.
- ✅ **Tested on my own libraries**: 3,000+ movies, about 700 anime and about 1,000 TV shows. The anime-specific sources (Shoko, Fanart.tv, AniList) have *not* been tested on a real setup.
- 🔧 **Not actively maintained**: it works as it is. If you want to improve it, please **fork it**, no need to ask.
- ⚠️ It writes to your Plex metadata. Try it on a few titles first; the **Undo** button restores the previous logo when Plex had an explicit one selected.

## Rule applied

For each title without a logo, in order:

1. logo in the library language, if it exists on TMDB (flagged "Logo available" if Plex did not take it);
2. logo already cached in Sonarr / Radarr (if the fallback language is English);
3. best logo in the **fallback language** (English by default);
4. logo with **no language** (configurable);
5. logo in the work's **original language** (configurable);
6. for anime (option): Shoko, Fanart.tv, AniList.

The "best" logo is chosen from its rating, width and aspect ratio.

**Prefer the fallback language** option: takes the English logo even if a logo exists in the library language (useful when the local logo is wrong or badly made).

## Usage

### Web GUI (Docker, recommended)

```bash
mkdir -p data && docker compose up -d --build
```

Then open **http://\<host\>:8766** in a browser. Everything is configured there:

- **Settings › Connectors**: Plex (address + token), TMDB (API key v3 or token v4), optional Sonarr / Radarr / Shoko / Fanart.tv / AniList, with a **Test** button for each;
- **Settings › General**: interface language (12 languages: English, French, German, Spanish, Italian, Portuguese, Dutch, Polish, Russian, Turkish, Japanese, Chinese), library and fallback languages, cache, monitoring and webhook options;
- **Titles**: load the libraries, **Analyze**, then apply the "To fix" titles to Plex: one by one (**Apply**), by selection (checkboxes) or all at once. **Ignore** skips a title's logo for good (listed under *Ignored*, **Restore** brings it back);
- **Monitoring**: new additions are handled automatically; **History**: what was applied, with **Undo**; **Logs**: live log.

![Monitoring](docs/monitoring.png)

![Connectors](docs/connectors.png)

On start, the container analyses the libraries (unless disabled), monitors new additions and listens for the Sonarr / Radarr webhook on port 8765.

The web GUI has no login by default. Set a password in **Settings › General › Security**, or with `WEB_PASSWORD` (and optionally `WEB_USER`, default `admin`), to protect it with HTTP Basic authentication. Keys are never sent back to the browser: they are shown masked.

Without Docker: `cargo run --release --no-default-features -- --server`.

### Desktop application

```bash
cargo run --release
```

Fill in Plex (address + token) and TMDB (API key v3 or token v4) in **Settings › Connectors**, pick the language, load the libraries, then **Analyze**. The **Monitoring** tab then handles new additions automatically. The desktop window is a native app (egui); its texts are French/English.


## Environment variables (server mode)

All optional: the settings are normally managed in the web GUI and stored in `config.json`. **When a variable is set it overrides the saved value at every start**, so leave it unset for anything you want to change from the GUI.

| Variable | Default | Purpose |
|---|---|---|
| `PLEX_URL` | `http://127.0.0.1:32400` | Plex server address |
| `PLEX_TOKEN` | — | Plex token |
| `TMDB_KEY` | — | TMDB API key v3 or token v4 |
| `UI_LANG` | `en` | Interface language: `en` or `fr` |
| `LIBRARY_LANG` | `fr` | Library language |
| `FALLBACK_LANG` | `en` | Fallback language |
| `PREFER_FALLBACK` | `false` | Prefer the fallback language even if a local logo exists |
| `APPLY_LOCALIZED` | `false` | Also apply the library-language logo when it exists on TMDB but Plex did not take it |
| `APPLY_LOCALIZED` | `false` | Also apply the library-language logo when it exists on TMDB but Plex did not take it |
| `LAST_RESORT` | `none` | `original` = use the original language as a last resort |
| `ACCEPT_NEUTRAL` | `true` | Accept logos with no language |
| `AUTO_APPLY` | `true` | Apply without confirmation |
| `REANALYSE_EXISTING` | `false` | Also re-analyse titles that already have a logo (**may overwrite hand-picked logos**) |
| `LIBRARIES` | all | Followed libraries, comma-separated (name or key) |
| `INTERVAL_MIN` | `10` | Interval between checks for new additions (minutes) |
| `FULL_SCAN_ON_START` | `true` | Full analysis at startup |
| `FULL_SCAN_EVERY_H` | `0` | Periodic full analysis (hours, 0 = never) |
| `WEB_PORT` | `8766` | Web GUI port |
| `WEB_USER`, `WEB_PASSWORD` | — | HTTP Basic login for the web GUI (`admin` by default) |
| `WEBHOOK_PORT` | `8765` | Webhook port |
| `WEBHOOK_SECRET` | — | Webhook secret (`?key=…` or `X-Webhook-Secret` header) |
| `DELAY_S` | `60` | Delay before analysis after a webhook |
| `PUBLIC_URL` | — | Address of this service as seen by Sonarr / Radarr (webhook creation) |
| `SONARR_URL`, `SONARR_KEY` | — | Sonarr |
| `RADARR_URL`, `RADARR_KEY` | — | Radarr |
| `SERVARR_CACHE` | `true` | Prefer logos already cached in Sonarr / Radarr |
| `CACHE_DAYS` | `7` | Local retention of TMDB responses (0 = disabled) |
| `ANIME` | `false` | Extra sources for anime |
| `FANART_KEY` | — | Fanart.tv API key |
| `SHOKO_URL`, `SHOKO_KEY` | — | Shoko Server (untested on a real server) |

`XDG_CONFIG_HOME` sets where settings, the TMDB cache and the log are stored (`/data` in Docker).

## More features (web GUI)

- **History and undo**: every applied logo is recorded (`history.json`); the History tab and the Undo button put back the logo that was selected before. If Plex had no explicit selection (it was showing its automatic default), the change cannot be undone.
- **Sorting and filters**: by title, year or date added; by library and by logo source. **CSV export** of all titles (`/api/export.csv`).
- **Current vs new logo** previews side by side; confirmation before *Apply all*.
- **Notifications**: Discord webhook, ntfy topic and/or Telegram bot, when logos are applied or when a new title has no logo (Settings › General).
- **Password**: set from Settings › General (stored in `config.json`), or with `WEB_USER` / `WEB_PASSWORD` (the environment wins).
- **Plex webhook** (Plex Pass): point Plex to the webhook port (`http://host:8765/?key=<secret>`); `library.new` events trigger an analysis.
- **Health check**: `/healthz` (no authentication), used by the Docker `HEALTHCHECK`.
- **Light / dark theme** (automatic by default) and 12 interface languages (new strings may fall back to English in some of them).

## Sonarr / Radarr webhook

In the app: Settings › Connectors › **Create the webhook** in Sonarr / Radarr, after filling in `Address of this app` (for example `http://192.168.1.20:8765`) under Settings › General. Or manually: Connect → Webhook, method POST, events *On Import / On Rename* (and *On Series Add* / *On Movie Added*). If a secret is set, append `?key=YOUR_SECRET` to the address.

## Security and limits

- **Re-analysing titles that already have a logo** can replace a hand-picked logo: Plex cannot tell the two apart. Leave this option off unless you need it.
- Settings (Plex token, keys) are stored in plain text in `config.json` (mode `600` on Linux/macOS).
- The web GUI and the webhook listen on all interfaces: set `WEB_PASSWORD` and `WEBHOOK_SECRET` if the ports are reachable from an untrusted network.
- Log messages and the notes attached to titles are in English; the French interface translates the common ones.
- The desktop demo mode calls no service.
- The Shoko part has not been tested on a real server.

## License

[MIT](LICENSE)
