//! Persisted settings and the app's data locations.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// `base`/vana-client, moved there from the project's old name (ffxi-linux) the first time.
fn app_dir(base: Option<PathBuf>) -> PathBuf {
    let base = base.unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("vana-client");
    let old = base.join("ffxi-linux");
    if !dir.exists() && old.is_dir() {
        let _ = std::fs::rename(&old, &dir);
    }
    dir
}

pub fn data_dir() -> PathBuf {
    app_dir(dirs::data_dir())
}

/// The PlayOnline Viewer's files, kept as its update leaves them (never run): its patch.ver gates a PlayOnline log-in.
pub fn viewer_dir() -> PathBuf {
    data_dir().join("PlayOnlineViewer")
}

/// A server-sent character name as a file name: letters and digits as they are, anything else (and a Windows device
/// name) as '_' and the name's bytes in hex, so the file stays in its folder and two names never share one.
fn name_file(name: &str) -> String {
    if !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric()) && !(cfg!(windows) && device_name(name)) {
        return format!("{name}.json");
    }
    format!("_{}.json", name.bytes().map(|b| format!("{b:02x}")).collect::<String>())
}

/// CON, PRN, AUX, NUL, COM0..9 and LPT0..9, which Windows opens as devices whatever the extension.
fn device_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    matches!(n.as_str(), "con" | "prn" | "aux" | "nul")
        || (n.len() == 4 && (n.starts_with("com") || n.starts_with("lpt")) && n.as_bytes()[3].is_ascii_digit())
}

/// A character's saved chat lines (the modern chat's history): in the data dir, or beside an FFXI_CONFIG copy.
pub fn chat_history_path(name: &str) -> PathBuf {
    let dir = match std::env::var_os("FFXI_CONFIG") {
        Some(p) => PathBuf::from(p).with_file_name("chat"),
        None => data_dir().join("chat"),
    };
    dir.join(name_file(name))
}

/// The regime folder: in the data dir, or beside an FFXI_CONFIG copy, so a test run never writes the player's.
fn regime_dir() -> PathBuf {
    match std::env::var_os("FFXI_CONFIG") {
        Some(p) => PathBuf::from(p).with_file_name("regime"),
        None => data_dir().join("regime"),
    }
}

/// A character's training regime state (client/regime.rs): a folder per server ("127.0.0.1-54002", its search
/// address) and a file per character, so a same-named character on another server has its file.
pub fn regime_path(server: &str, name: &str) -> PathBuf {
    regime_dir().join(server).join(name_file(name))
}

/// Where earlier builds kept a character's regime (by name alone), read when the server's file is not there yet;
/// with FFXI_CONFIG, the data dir's by-name file too.
pub fn regime_legacy_paths(name: &str) -> Vec<PathBuf> {
    let mut v = vec![regime_dir().join(name_file(name))];
    v.extend(regime_moved(std::env::var_os("FFXI_CONFIG").is_some()).map(|d| d.join(name_file(name))));
    v
}

/// With FFXI_CONFIG, the data dir's file for this server and character: builds up to 1.0.5 kept every run's regime
/// there, so it is read before the by-name files while the one beside the config is not there yet.
pub fn regime_moved_path(server: &str, name: &str) -> Option<PathBuf> {
    regime_moved(std::env::var_os("FFXI_CONFIG").is_some()).map(|d| d.join(server).join(name_file(name)))
}

/// The data dir's regime folder when FFXI_CONFIG puts the current one elsewhere.
fn regime_moved(config_copy: bool) -> Option<PathBuf> {
    config_copy.then(|| data_dir().join("regime"))
}

/// The servers' certificate fingerprints (net/tls.rs): in the data dir, or beside an FFXI_CONFIG copy.
pub fn known_servers_path() -> PathBuf {
    match std::env::var_os("FFXI_CONFIG") {
        Some(p) => PathBuf::from(p).with_file_name("known_servers.json"),
        None => data_dir().join("known_servers.json"),
    }
}

pub fn server_catalogues_path() -> PathBuf {
    match std::env::var_os("FFXI_CONFIG") {
        Some(p) => PathBuf::from(p).with_file_name("server_catalogues.json"),
        None => data_dir().join("server_catalogues.json"),
    }
}

pub fn server_catalogue_key_search(ip: std::net::Ipv4Addr, port: u16) -> String {
    format!("{ip}-{port}")
}

pub fn server_catalogue_key_login(host: &str, auth_port: u16) -> String {
    format!("{}-{auth_port}", host.trim().to_ascii_lowercase())
}

pub fn active_server_keys(cfg: &Config, search: Option<(std::net::Ipv4Addr, u16)>) -> Vec<String> {
    let mut keys = Vec::new();
    if let Some((ip, port)) = search {
        keys.push(server_catalogue_key_search(ip, port));
    }
    let login = server_catalogue_key_login(&cfg.server, cfg.auth_port);
    if keys.first().is_some_and(|s| *s != login) {
        keys.push(login);
    } else if search.is_none() && !cfg.server.trim().is_empty() {
        keys.push(login);
    }
    keys
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServerCatalogueEntry {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub repo: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mods: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dats: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// Search IP-port key rows only: the login host-port key for this server (so lobby Save does not touch other servers).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub paired_login: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServerCatalogues {
    #[serde(default = "server_catalogues_format")]
    format: u32,
    #[serde(default)]
    servers: std::collections::BTreeMap<String, ServerCatalogueEntry>,
}

fn server_catalogues_format() -> u32 {
    1
}

impl ServerCatalogues {
    pub fn load() -> Self {
        let path = server_catalogues_path();
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Self::default(),
            Err(e) => {
                log::warn!("server catalogues: {}: {e}", path.display());
                return Self::default();
            }
        };
        serde_json::from_str(&text).unwrap_or_else(|e| {
            log::warn!("server catalogues: {} does not read ({e}); ignored", path.display());
            Self::default()
        })
    }

    pub fn save(&self) -> Result<()> {
        let path = server_catalogues_path();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension(format!("json.{}.tmp", std::process::id()));
        let mut f = std::fs::File::create(&tmp)?;
        use std::io::Write;
        f.write_all(serde_json::to_string_pretty(self)?.as_bytes())?;
        f.sync_all()?;
        std::fs::rename(&tmp, &path)?;
        Ok(())
    }

    pub fn get(&self, key: &str) -> Option<&ServerCatalogueEntry> {
        self.servers.get(key)
    }

    pub fn set(&mut self, key: &str, entry: ServerCatalogueEntry) {
        if entry.repo.is_empty() && entry.mods.is_none() && entry.dats.is_none() {
            self.servers.remove(key);
        } else {
            self.servers.insert(key.to_string(), entry);
        }
    }

    pub fn clear(&mut self, key: &str) {
        self.servers.remove(key);
    }

    pub fn list(&self) -> impl Iterator<Item = (&String, &ServerCatalogueEntry)> {
        self.servers.iter()
    }

    pub fn url_for(&self, keys: &[String], list_file: &str) -> Option<String> {
        for key in keys {
            let Some(e) = self.servers.get(key) else { continue };
            let raw = if list_file == "mods.json" {
                e.mods.clone().or_else(|| (!e.repo.is_empty()).then(|| e.repo.clone()))
            } else {
                e.dats.clone().or_else(|| (!e.repo.is_empty()).then(|| e.repo.clone()))
            };
            let Some(v) = raw.filter(|s| !s.is_empty()) else { continue };
            if v.starts_with("http") {
                return Some(v);
            }
            if let Some(u) = expand_server_catalogue(&v, list_file) {
                return Some(u);
            }
            if v.starts_with('/') || v.contains(std::path::MAIN_SEPARATOR) {
                return Some(v);
            }
        }
        None
    }
}

/// `owner/repo` or `owner/repo@branch` → raw JSON URL under `catalogue/` (default branch `master`).
pub fn expand_server_catalogue(repo: &str, list_file: &str) -> Option<String> {
    let trimmed = repo.trim().trim_end_matches('/').trim_end_matches(".git");
    if trimmed.is_empty() {
        return None;
    }
    let (repo_part, branch) = match trimmed.rsplit_once('@') {
        Some((left, right)) if left.contains('/') && !left.contains("://") => (left, right.trim()),
        _ => (trimmed, "master"),
    };
    let mut s = repo_part.to_string();
    if let Some(rest) = s.strip_prefix("https://raw.githubusercontent.com/") {
        let base = rest.trim_end_matches('/');
        if base.ends_with("/master") || base.ends_with("/main") {
            return Some(format!("https://raw.githubusercontent.com/{base}/catalogue/{list_file}"));
        }
        return Some(format!("https://raw.githubusercontent.com/{base}/{branch}/catalogue/{list_file}"));
    }
    if let Some(rest) = s.strip_prefix("https://github.com/") {
        s = rest.to_string();
    }
    if s.contains("://") {
        return None;
    }
    if s.starts_with('/') || (cfg!(windows) && s.contains(':')) {
        return Some(PathBuf::from(s).join("catalogue").join(list_file).to_string_lossy().into_owned());
    }
    if s.contains('/') && !s.starts_with('/') {
        return Some(format!("https://raw.githubusercontent.com/{s}/{branch}/catalogue/{list_file}"));
    }
    None
}

/// The change notes an update left for the restarted client (client/notes.rs): in the data dir, or beside an
/// FFXI_CONFIG copy.
pub fn whats_new_path() -> PathBuf {
    match std::env::var_os("FFXI_CONFIG") {
        Some(p) => PathBuf::from(p).with_file_name("whats-new.json"),
        None => data_dir().join("whats-new.json"),
    }
}

/// The client's log: in the data dir, or beside an FFXI_CONFIG copy (test runs keep theirs).
pub fn log_path() -> PathBuf {
    match std::env::var_os("FFXI_CONFIG") {
        Some(p) => PathBuf::from(p).with_file_name("vana-client.log"),
        None => data_dir().join("vana-client.log"),
    }
}

/// A test run's copy of the config (FFXI_CONFIG): saving it never touches the user's file.
pub fn is_copy() -> bool {
    std::env::var_os("FFXI_CONFIG").is_some()
}

/// FFXI_CONFIG points test runs at a copy, so they never write the user's file.
pub(crate) fn config_path() -> PathBuf {
    std::env::var_os("FFXI_CONFIG")
        .map(PathBuf::from)
        .unwrap_or_else(|| app_dir(dirs::config_dir()).join("config.json"))
}

/// Interface Size's range in percent (Settings steps it by 5). The low end is for scaled desktops: egui multiplies
/// the monitor's scale into the layer's size, so 20% at 300% is what 60% is at 100%.
pub const MODERN_SCALE: (u32, u32) = (20, 150);

/// Menu Size's steps of a `window` after the window's, as (fraction, size): 95 %, 90 % ... while the height stays
/// 512 or more (the v5 tool). Settings lists them; a first start (client/screen.rs) picks one.
pub fn ui_steps(window: [u32; 2]) -> Vec<(f32, [u32; 2])> {
    let [w, h] = window;
    let mut v = Vec::new();
    let mut f = 0.95;
    while h as f32 * f >= 512.0 && f > 0.3 {
        v.push((f, [(w as f32 * f).round() as u32, (h as f32 * f).round() as u32]));
        f -= 0.05;
    }
    v
}

/// Menu Size (0037 / 0038) when the window goes from `old` to `new`: one of the old window's steps moves to the same
/// step of the new one (the last there is, else the window's), so menus keep their share of the window; None leaves
/// any other size as it is.
pub fn ui_step_moved(old: [u32; 2], new: [u32; 2], ui: [u32; 2]) -> Option<[u32; 2]> {
    let i = ui_steps(old).iter().position(|s| s.1 == ui)?;
    let new = ui_steps(new);
    Some(new.get(i).or(new.last()).map_or([0, 0], |s| s.1))
}

/// A login that worked: the server, the account (the Square Enix ID for PlayOnline), PlayOnline's member ID, and its
/// Remember password with the password(s) sealed for that server and account (secret.rs), and its Trust this
/// computer with the server's trust token, sealed the same way.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedLogin {
    pub server: String,
    pub username: String,
    pub pol_id: String,
    pub remember_password: bool,
    pub saved_password: String,
    pub trust_computer: bool,
    pub trust_token: String,
    /// Fields of a newer client, kept as they are.
    #[serde(flatten)]
    pub unknown: serde_json::Map<String, serde_json::Value>,
}

/// Server names compare without case or outer spaces ("PlayOnline", "playonline").
fn same_server(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

/// A server's key in `server_game_dirs`: as same_server compares them.
fn server_key(server: &str) -> String {
    server.trim().to_ascii_lowercase()
}

/// What a server's rest ticks look like, as learnt (client/resttick.rs keeps it moving).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RestModel {
    /// From the rest's start to the first heal seen (seconds), a mean over rests.
    pub first: f32,
    /// The intervals after each heal, means over rests; the last stands for every later one.
    pub gaps: Vec<f32>,
    /// How many rests each value holds ([first, gaps...]), capped so later rests still move it.
    pub seen: Vec<u32>,
    /// The server's look period (its ticks land on the first look after their time); 0: on time.
    pub period: f32,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Holds the "FINAL FANTASY XI" folder, laid out as the Windows installer does.
    pub game_dir: PathBuf,
    pub installed: bool,

    pub server: String,
    /// The login's account; the Square Enix ID for PlayOnline.
    pub username: String,
    /// PlayOnline's member ID (8 characters), for the PlayOnline server.
    pub pol_id: String,
    /// Logins that worked, most recent first: the login screen's Server and Account lists (not retail).
    pub logins: Vec<SavedLogin>,
    /// A server's own game folder (Account > Game files), by server name (trimmed, lowercase), for a server whose text
    /// ids follow older or newer game files than `game_dir`'s, such as one that pins its own copy. Not retail, where
    /// each server ships its install.
    pub server_game_dirs: std::collections::BTreeMap<String, PathBuf>,
    /// The game folder this login uses: its server's in `server_game_dirs`, none for `game_dir` (set by
    /// enter_server_game_dir at login).
    #[serde(skip)]
    pub login_game_dir: Option<PathBuf>,
    /// The login screen's Remember password (not retail), and the password sealed for this server and account
    /// (secret.rs; hex, empty when none).
    pub remember_password: bool,
    pub saved_password: String,
    /// The login screen's Trust this computer (not retail): with two-factor sign-in, the server's trust token is kept
    /// (secret.rs; hex, empty when none) and sent instead of the one-time code.
    pub trust_computer: bool,
    pub trust_token: String,
    pub auth_port: u16,
    pub data_port: u16,
    pub view_port: u16,
    pub profile_port: u16,
    pub irc_port: u16,
    /// Version string sent to the lobby; LSB rejects clients older than its CLIENT_VER. A patch applied to the game
    /// files moves it up (follow_applied_version).
    pub client_version: String,
    /// cpal output device id ("pipewire:..."); empty = the system default.
    pub audio_device: String,
    /// Frame limit in frames per second (one of FRAME_LIMITS), 0 = unlimited. Not a retail option;
    /// game ticks stay at 60 Hz and motions at 30 frames a second whatever this is.
    pub frame_limit: u32,
    /// Anisotropic filtering for scenery, models and the creator (1 = off, up to 16). Not a retail option.
    pub anisotropy: u16,
    /// Anti-aliasing of the 3D scene: 0 off (retail), 1 SMAA (was FXAA before 2026-11-04). Not a retail option.
    pub antialias: u32,
    /// Colour grading of the 3D scene: 0 off (retail), 1 Vivid, 2 Warm, 3 Cool, 4 Film (render/scale.rs). Not a
    /// retail option.
    pub grading: u32,
    /// The scene's temporal upscaler (render/upscale): 0 off (the scaling pass alone), 1 AMD FSR 3.1, 2 an external
    /// engine fed the same inputs (the neural pass, through the raw Vulkan handles). Not a retail option.
    pub upscaler: u32,
    /// The upscaler's quality mode, the output-to-render ratio: 0 Native AA (1.0), 1 Quality (1.5), 2 Balanced (1.7),
    /// 3 Performance (2.0), 4 Ultra Performance (3.0).
    pub upscale_quality: u32,
    /// FSR's RCAS sharpening, 0 (off) .. 100.
    pub upscale_sharpness: u32,
    /// The upscaler's input shown in place of the scene: 0 none, 1 motion vectors, 2 depth, 3 reactive mask,
    /// 4 transparency and composition mask. Set by /updebug for the session, never saved.
    #[serde(skip)]
    pub upscale_debug: u32,
    /// Neural rendering by the engine library (vana_nr_dispatch) on the render-size colour before the upscale, with
    /// any Upscaling, Off included. Not a retail option.
    pub neural: bool,
    /// How far scenery, actors and effects draw, in percent of retail's distance (the zone's, scaled by the
    /// Clipping setting); 0 = no limit. Not a retail option.
    pub draw_distance: u32,
    /// Milliseconds between the datagrams sent to a private server's zone server (50..400; 400 is the game's, which a
    /// PlayOnline sign-in always keeps). The server answers each one, so its updates come sooner. Not a retail option.
    pub send_interval: u32,
    /// Movement Rate: the retail frames a second our own character moves in, 30 (the game's, two ticks a frame) or 60
    /// (one tick a frame, as retail plays with an fps add-on): the drawn place and turn ease once per frame either way.
    /// Not a retail option.
    pub move_rate: u32,
    /// Party and alliance rows show TP (retail config 0xae bit 0, default off; ours on, as the add-ons do).
    pub party_tp: bool,
    /// Per-window opacity the player set (no row for it yet), by window: a modern panel's id, a mod's window
    /// ("mod:<mod>:<window>") or a mod's HUD window ("hud:<mod>:<window>"). It wins over a mod's.
    #[serde(default)]
    pub window_opacity: std::collections::BTreeMap<String, f32>,
    /// Not retail (Settings' Lamp Lights): real point lights at the zones' lamps in place of their baked lamplight
    /// (client/lamps.rs).
    pub lamp_lights: bool,
    /// Auto-target picks the closest monster fighting our side (in front first, else behind) and keeps us engaged;
    /// not retail (the server picks in a front cone, or lets us go).
    pub closest_auto_target: bool,
    /// Not retail (Settings' Light Shading Smooth): the scenery's point lights per pixel with a soft edge, in place of
    /// retail's per-vertex lights with a hard cut at the range.
    pub smooth_lights: bool,
    /// Not retail (Settings' Material Maps): normal / roughness / metal maps from the material pack (material.rs); 0
    /// off, 1..3 Low / Medium / High, their strength.
    pub material_maps: u32,
    /// Character shadows: 0 retail's (blob / silhouette), 1 real (a shadow map from the sun, render/sunshadow.rs,
    /// retail's where there is no sun). Not a retail option.
    pub actor_shadows: u32,
    /// The real shadows' map size in texels (1024, 2048 or 4096; render/sunshadow.rs). Not a retail option.
    pub shadow_map: u32,
    /// Ambient occlusion on the scenery (render/ssao.rs). Not a retail option.
    pub ssao: bool,
    /// The Game Master window (ours, client/gm.rs): its request (c2s 0x1F0) goes out at a zone-in only while this is
    /// on and only to a private server. No Settings row: only a server with its GM extension can use it, so it is set
    /// in config.json by hand.
    pub gm_window: bool,
    /// The client language PlayOnline would hand the game (retail DAT_10457bd8 +8, dat::lang): "ja", "en", "de" or
    /// "fr". Only the auto-translate dictionary (its file, word keys and compares) and German's quotation marks follow
    /// it so far; every other text of the client stays English. No Settings row; set in config.json by hand.
    pub language: String,
    /// The version whose change notes were last shown (client/notes.rs): a newer client shows the notes since. A
    /// config from before the notes has none, so its first newer build shows that build's.
    #[serde(default)]
    pub notes_seen: String,
    /// The Timers (the bundled Timers mod's windows): the classic window's dock (0 left, 1 right, 2 top), its drawer
    /// out, folded sections (a bit each; the modern UI's three windows' folds).
    pub timers_dock: u32,
    pub timers_out: bool,
    pub timers_folded: u8,
    /// The training regime window's drawer out (client/regime.rs; the bundled Training Regime mod's window).
    pub regime_out: bool,
    /// The minimap (the bundled Minimap mod's window): its classic place (0 top right, 1 top left), size (0..2) and
    /// the map pixels across (the wheel's zoom).
    pub minimap_dock: u32,
    pub minimap_size: u32,
    pub minimap_span: f32,
    /// The HUD maps' opacity and the minimap marker's shading, 0..1: the last the Map Overlay mod gave (client option
    /// map_opacity), kept so it holds while the mod is off. No Settings row: the mod's page sets it.
    pub map_overlay_opacity: f32,
    /// Ours: resting's ticks as learnt per server (by its search address, "ip-port"; client/resttick.rs).
    pub rest_models: std::collections::BTreeMap<String, RestModel>,
    /// The drawn cursor's size (config 0021 off) in percent of retail's pixels on screen; 0 = auto (grows with the
    /// window height from 720). Not retail: it was sized for 640 x 480. The .ani cursors keep their size.
    pub cursor_size: u32,
    /// A key press hides the mouse cursor until the mouse moves (retail, FUN_10125f70(0)); off keeps it shown (ours).
    pub keys_hide_cursor: bool,
    /// Ours (user, 2026-11-02): Mouse/Cam.'s Camera Keys, the keys' X / Y sense apart from the mouse: 0 Same (the
    /// camera rows, keys and mouse alike, as retail), 1 normal, 2 inverted.
    pub cam_keys_x: u32,
    pub cam_keys_y: u32,
    /// Ours (user, 2026-10-25): containers whose sort window's Auto stays on, bit = container: a new item there sorts
    /// it again. Retail's Auto sorts once; Manual turns ours off.
    pub auto_sort: u32,
    /// The "FINAL FANTASY XI Config" tool's values by registry name (HKLM\...\FinalFantasyXI\0000..0043,
    /// read at start-up by FUN_10016c30); missing ones take TOOL_DEFAULTS.
    pub tool: std::collections::BTreeMap<String, u32>,
    /// Projection aspect from the config ratio (0x43 / 0xab, FUN_100147a0) instead of the window's. Not retail's
    /// default: retail always used the ratio.
    pub retail_aspect: bool,
    /// The monitor full screen and borderless go on, by its name (empty = the first). Not retail: Wayland can't
    /// tell which monitor is the main one.
    pub monitor: String,
    /// The graphics adapter by name (empty = the high-performance one); read at start-up. Not retail.
    pub gpu: String,
    /// Set by builds that halved the background the first time a software adapter (WARP, llvmpipe) was seen; no
    /// longer read (low_spec_defaults runs on a first start only), kept so those configs load. Not retail.
    pub software_gpu_seen: bool,
    /// No config file was there to load: the UI sizes are picked from the screen once its window opens
    /// (client/screen.rs).
    #[serde(skip)]
    pub first_start: bool,
    /// FFXiMain's options by config id (the in-game and lobby Config menus).
    pub game: crate::gamecfg::GameConfig,
    /// DAT overlays (not retail; dat::overlay): folders under mods_dir(), highest priority first.
    pub mods: Vec<ModRef>,
    /// Not retail (docs/modern-ui.md): the modern UI layer instead of the retail HUD windows it replaces, its panels'
    /// places by character, then panel, and the chat window's font size in points.
    pub modern_ui: bool,
    pub(crate) nameplates: crate::client::nameplates::Mode,
    /// The modern layer's size in percent of its 1080-line design.
    pub modern_scale: u32,
    /// How opaque the modern windows' backgrounds are (0.1 ..= 1).
    pub modern_opacity: f32,
    pub modern_places: std::collections::BTreeMap<String, ModernLayout>,
    pub modern_chat_font: f32,
    /// The modern edge windows folded to their tabs, by panel (the minimap, Wide Scan).
    pub modern_folded: std::collections::BTreeMap<String, bool>,
    /// The Wide Scan flyout's kinds shown: 2 NPCs, 4 monsters (players, 1, always: LSB sends none).
    pub modern_scan_kinds: u8,
    /// The modern chat's All tab shows the battle lines too (the Battle tab has them alone).
    pub modern_battle_in_all: bool,
    /// The modern chat merges an action's lines that differ only in their number (BattleMod's condensing).
    pub modern_condense: bool,
    /// The modern chat's tabs hidden by its settings, by name (All always shows).
    pub modern_chat_hidden: Vec<String>,
    /// The list search's recent picks by character, newest first (listsearch.rs).
    pub modern_recent: std::collections::BTreeMap<String, Vec<String>>,
    /// The modern UI's mode presets (client/modern/modes.rs).
    pub modern_modes: ModernModes,
    /// Favourites by character, in the strip's order (client/favs.rs), and whether the strip shows (/favs).
    pub modern_favourites: std::collections::BTreeMap<String, Vec<String>>,
    pub modern_fav_strip: bool,
    /// How fast a mouse drag turns the camera, in % of the old fixed speed (ours; the controller is not touched).
    pub mouse_camera_speed: u32,
    /// Read a game controller (client/gamepad.rs; retail: padmode000's first flag).
    pub gamepad: bool,
    /// Stick travel ignored around the centre as a fraction of full: retail's 42 of 127 (ours round).
    pub gamepad_deadzone: f32,
    /// Read the pad while the window is in the background (padmode000's [4], DISCL_BACKGROUND).
    pub gamepad_background: bool,
    /// The pad rumbles with effects' quakes and the chat call (padmode000's [1], "Enable Force Feedback").
    pub gamepad_rumble: bool,
    /// The button settings in retail's padsin000 format (FFXiPadConfig's registry value: 32 numbers, XInput button
    /// numbers or axis codes 32 + n); empty = gamepad::DEFAULT_PADSIN.
    pub gamepad_padsin: String,
    /// padexsin000, the map used while slot 34 is held; empty = gamepad::DEFAULT_PADEXSIN.
    pub gamepad_padexsin: String,
    /// padguid000: the controller that plays, its DirectInput instance GUID as FFXiPadConfig writes it
    /// ("{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}"); empty = retail's padguid000, else the first controller.
    pub gamepad_padguid: String,
    /// Read an XInput controller through XInput (padmode000's [5], "Use XInput"); unset: retail's padmode000, else on.
    pub gamepad_xinput: Option<bool>,
    /// A DirectInput controller's sliders take axis codes 7 and 8 (padmode000's [2]); unset as gamepad_xinput.
    pub gamepad_sliders: Option<bool>,
    /// A DirectInput controller's hat switch takes axis codes 9 and 10 (padmode000's [3]); unset as gamepad_xinput.
    pub gamepad_hat: Option<bool>,
    /// LAN voice chat (ours, hidden: Ctrl+Alt+Shift+V).
    pub voice: crate::voice::Settings,
    /// Fields a newer client wrote, kept and saved back as they are: an older client drops nothing it doesn't know.
    #[serde(flatten)]
    pub unknown: serde_json::Map<String, serde_json::Value>,
}

/// The modern UI's mode presets: per mode (Exploration, Combat, Management) the HUD panels it hides, the panels shown
/// in every mode, and whether panels fade in and out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModernModes {
    pub hidden: [Vec<String>; 3],
    pub pinned: Vec<String>,
    pub fades: bool,
}

impl ModernModes {
    /// The one Timers window became three (recasts, buffs, debuffs): a mode or pin that named it names them.
    pub fn split_timers(&mut self) {
        for list in self.hidden.iter_mut().chain(std::iter::once(&mut self.pinned)) {
            if let Some(k) = list.iter().position(|p| p == "timers") {
                list.splice(k..=k, ["timers_recasts", "timers_buffs", "timers_debuffs"].map(String::from));
            }
        }
    }
}

impl Default for ModernModes {
    fn default() -> Self {
        // Combat hides the location panel (user, 2026-11-01) and the training regime; the skillchain helper only in
        // combat.
        let v = |ids: &[&str]| ids.iter().map(|s| s.to_string()).collect();
        Self {
            hidden: [v(&["skillchains"]), v(&["where", "regime"]), v(&["skillchains"])],
            pinned: Vec::new(),
            fades: true,
        }
    }
}

/// A modern UI panel's place: its left and top (or, for the panels that grow upward, its bottom `b`) as fractions of the
/// screen, so it keeps its place whatever the Interface Size or the resolution; for the chat window its room in points
/// (0: the default); or docked on another panel.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModernPlace {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub b: f32,
    pub dock: Option<ModernDock>,
    /// An edge window let go away from the edges: it stands at x / y with its whole frame.
    pub float: bool,
    /// An edge window held by the top (1) or the bottom (2) edge, x its left; 0 the left or right edge by x's sign.
    pub edge: u8,
}

/// A panel sitting on another: `gap` points between its bottom and the other's top, `dx` from the other's left, or
/// from its right (`right`) for one placed from the right edge, whose left moves as it folds or grows.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ModernDock {
    pub to: String,
    pub gap: f32,
    pub dx: f32,
    #[serde(default)]
    pub right: bool,
}

/// A character's panel places by panel id.
pub type ModernLayout = std::collections::BTreeMap<String, ModernPlace>;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct ModRef {
    pub name: String,
    pub enabled: bool,
    /// A Lua mod's switch kept per character and / or per job (not retail): `on` holds a character's ("<World>-<Name>",
    /// client/uiconf.rs), a job's ("WHM") or a character's job's ("<World>-<Name>/WHM"); one never switched follows
    /// `enabled`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub per_character: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub per_job: bool,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub on: std::collections::BTreeMap<String, bool>,
}

impl ModRef {
    pub fn new(name: impl Into<String>, enabled: bool) -> Self {
        ModRef { name: name.into(), enabled, ..Default::default() }
    }

    /// The key of `on` this character and job switch (none without a scope, or before the scope's job or character
    /// is known).
    pub fn key(&self, character: Option<&str>, job: Option<&str>) -> Option<String> {
        match (self.per_character, self.per_job) {
            (false, false) => None,
            (true, false) => character.map(str::to_string),
            (false, true) => job.map(str::to_string),
            (true, true) => Some(format!("{}/{}", character?, job?)),
        }
    }

    /// Whether it runs for this character and job: its switch, else `enabled`; none while a scope's job or
    /// character is not known yet.
    pub fn active(&self, character: Option<&str>, job: Option<&str>) -> Option<bool> {
        if !self.per_character && !self.per_job {
            return Some(self.enabled);
        }
        let k = self.key(character, job)?;
        Some(self.on.get(&k).copied().unwrap_or(self.enabled))
    }

    /// A scope row changed: the key this character and job switch now (with no scope left, `enabled`) takes the state
    /// they had, so changing the scope alone never turns the mod on or off for them. Unknown (the scope's job not
    /// known yet): only the scope changes.
    pub fn set_scope(&mut self, character: Option<&str>, job: Option<&str>, per_character: bool, per_job: bool) {
        let before = self.active(character, job);
        (self.per_character, self.per_job) = (per_character, per_job);
        let Some(on) = before else { return };
        match self.key(character, job) {
            Some(k) => {
                self.on.insert(k, on);
            }
            None if !per_character && !per_job => self.enabled = on,
            None => {}
        }
    }

    /// Switched on or off for this character and job: its switch with a scope; without one, or in the lobby (no
    /// character yet), `enabled`, which every one never switched follows. In game before a Per Job mod's job is known
    /// there is nothing to switch: false.
    pub fn switch(&mut self, character: Option<&str>, job: Option<&str>, on: bool) -> bool {
        match self.key(character, job) {
            Some(k) => {
                self.on.insert(k, on);
                true
            }
            None if character.is_none() || (!self.per_character && !self.per_job) => {
                self.enabled = on;
                true
            }
            None => false,
        }
    }
}

/// Where mod folders live.
pub fn mods_dir() -> PathBuf {
    // VANA_MODS_DIR: another mods folder for test runs; a test config (FFXI_CONFIG) with a mods folder beside it uses
    // that one, as its Lua mods do.
    if let Some(d) = std::env::var_os("VANA_MODS_DIR") {
        return PathBuf::from(d);
    }
    match std::env::var_os("FFXI_CONFIG").map(|p| PathBuf::from(p).with_file_name("mods")) {
        Some(d) if d.is_dir() => d,
        _ => data_dir().join("mods"),
    }
}

/// The enabled mods' folders, highest priority first (none with FFXI_NO_MODS set).
pub fn enabled_mod_dirs() -> Vec<PathBuf> {
    if std::env::var_os("FFXI_NO_MODS").is_some() {
        return Vec::new();
    }
    Config::load().mods.iter().filter(|m| m.enabled).map(|m| mods_dir().join(&m.name)).filter(|d| d.is_dir()).collect()
}

/// Merged overlay DATs (rebuilt when a source changes).
pub fn merged_dir() -> PathBuf {
    app_dir(dirs::cache_dir()).join("merged")
}

/// The mod catalogue's last list and its downloads.
pub fn catalogue_dir() -> PathBuf {
    app_dir(dirs::cache_dir()).join("catalogue")
}

/// Config-tool values with our defaults (FFXiMain's default in the comment where it differs).
pub const TOOL_DEFAULTS: &[(&str, u32)] = &[
    ("0000", 1),    // MIP mapping (FFXiMain 0)
    ("0001", 1280), // window width (FFXiMain 640, the tool 800)
    ("0002", 800),  // window height (480 / 600)
    ("0003", 0),    // background width, 0 = the window's (FFXiMain 512, the tool 800)
    ("0004", 0),    // background height (512 / 600)
    ("0007", 1),    // sound
    ("0011", 2),    // environment animation (FFXiMain 1)
    ("0017", 1),    // bump mapping (FFXiMain 0)
    ("0018", 1),    // texture compression
    ("0019", 1),    // map compression
    ("0021", 0),    // hardware mouse
    ("0022", 1),    // opening movie
    ("0023", 0),    // simplified character creation
    ("0028", 0),    // gamma base 0.0
    ("0029", 12),   // sound effect channels
    ("0030", 0),    // 3D LCD mode
    ("0034", 1),    // window mode (FFXiMain 0 full screen)
    ("0035", 1),    // sound in the background (FFXiMain 0)
    ("0036", 0),    // font quality
    ("0037", 0),    // UI width, 0 = the window's
    ("0038", 0),    // UI height
    ("0040", 0),    // graphics stabilization
    ("0043", 0),    // screenshots at screen size
];

/// Choices for `frame_limit` (0 = unlimited).
pub const FRAME_LIMITS: [u32; 14] = [30, 60, 75, 90, 100, 120, 144, 165, 180, 200, 240, 300, 360, 0];

impl Default for Config {
    fn default() -> Self {
        Self {
            game_dir: data_dir().join("game"),
            installed: false,
            server: "127.0.0.1".into(),
            username: String::new(),
            pol_id: String::new(),
            logins: Vec::new(),
            server_game_dirs: Default::default(),
            login_game_dir: None,
            remember_password: false,
            saved_password: String::new(),
            trust_computer: false,
            trust_token: String::new(),
            auth_port: 54231,
            data_port: 54230,
            view_port: 54001,
            profile_port: 51220,
            irc_port: 51240,
            client_version: "30261006_0".into(),
            audio_device: String::new(),
            frame_limit: 300,
            anisotropy: 16,
            antialias: 0,
            grading: 0,
            upscaler: 0,
            upscale_quality: 1,
            upscale_sharpness: 50,
            upscale_debug: 0,
            neural: false,
            draw_distance: 0,
            send_interval: 400,
            move_rate: crate::client::ground::MOVE_RATE_GAME,
            party_tp: true,
            window_opacity: Default::default(),
            gm_window: false,
            language: "en".into(),
            notes_seen: env!("CARGO_PKG_VERSION").into(),
            lamp_lights: true,
            closest_auto_target: true,
            smooth_lights: false,
            material_maps: 0,
            actor_shadows: 0,
            shadow_map: 2048,
            ssao: false,
            timers_dock: 0,
            timers_out: true,
            timers_folded: 0,
            regime_out: true,
            minimap_dock: 0,
            minimap_size: 1,
            minimap_span: 160.0,
            map_overlay_opacity: 0.6,
            rest_models: Default::default(),
            cursor_size: 0,
            keys_hide_cursor: true,
            cam_keys_x: 0,
            cam_keys_y: 0,
            auto_sort: 0,
            mods: Vec::new(),
            modern_ui: false,
            nameplates: Default::default(),
            modern_scale: 60,
            modern_opacity: 0.85,
            modern_places: Default::default(),
            modern_chat_font: 15.0,
            modern_folded: Default::default(),
            modern_scan_kinds: 7,
            modern_battle_in_all: true,
            modern_condense: true,
            modern_chat_hidden: Vec::new(),
            modern_recent: Default::default(),
            modern_modes: Default::default(),
            modern_favourites: Default::default(),
            modern_fav_strip: true,
            mouse_camera_speed: 100,
            gamepad: true,
            gamepad_deadzone: 0.33,
            gamepad_background: false,
            gamepad_rumble: true,
            gamepad_padsin: String::new(),
            gamepad_padexsin: String::new(),
            gamepad_padguid: String::new(),
            gamepad_xinput: None,
            gamepad_sliders: None,
            gamepad_hat: None,
            voice: Default::default(),
            unknown: Default::default(),
            tool: Default::default(),
            retail_aspect: false,
            monitor: String::new(),
            gpu: String::new(),
            software_gpu_seen: false,
            first_start: false,
            game: Default::default(),
        }
    }
}

/// What a "FINAL FANTASY XI" folder lacks of the files a login reads first (its file tables, FFXiMain.dll); none:
/// it can be a server's game folder.
pub fn game_files_missing(ffxi_dir: &std::path::Path) -> Option<&'static str> {
    if !ffxi_dir.join("VTABLE.DAT").is_file() {
        Some("VTABLE.DAT")
    } else if !ffxi_dir.join("FTABLE.DAT").is_file() {
        Some("FTABLE.DAT")
    } else if !crate::dat::ffximain(ffxi_dir).is_file() {
        Some("FFXiMain.dll")
    } else {
        None
    }
}

impl Config {
    /// The cursor's on-screen scale for a window `height` pixels high.
    pub fn cursor_scale(&self, height: u32) -> f32 {
        match self.cursor_size {
            0 => ((height as f32 / 720.0) * 2.0).round().max(2.0) / 2.0,
            n => n as f32 / 100.0,
        }
    }

    pub fn load() -> Self {
        let path = config_path();
        let mut c: Self = match std::fs::read(&path) {
            Ok(b) => serde_json::from_slice(&b).unwrap_or_else(|e| {
                // Copied aside first, so the save that follows can't lose it.
                let aside = path.with_extension("json.bad");
                log::error!("{}: {e}; copied to {} and the defaults used", path.display(), aside.display());
                let _ = std::fs::copy(&path, &aside);
                Self::default()
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self { first_start: true, ..Self::default() },
            // There but unreadable: not a first start, so nothing saves over it unprompted.
            Err(e) => {
                log::error!("{}: {e}; the defaults used", path.display());
                Self::default()
            }
        };
        // A config from before the lists: its one login starts them.
        if c.logins.is_empty() && !c.server.trim().is_empty() && !c.username.trim().is_empty() {
            c.remember_login();
        }
        c.modern_modes.split_timers();
        c.follow_applied_version();
        // Movement Rate has two values; a hand-edited other one runs at the game's and is saved as it.
        if c.move_rate != crate::client::ground::MOVE_RATE_TICK {
            c.move_rate = crate::client::ground::MOVE_RATE_GAME;
        }
        c
    }

    /// `language` as the client's (an unknown value is English).
    pub fn client_language(&self) -> crate::dat::items::Lang {
        crate::dat::items::Lang::parse(&self.language).unwrap_or(crate::dat::items::Lang::En)
    }

    /// The lobby version follows the game files, as retail's does: a patch applied here (crate::patch's stamp file)
    /// newer than the saved `client_version` replaces it. A newer or hand-written saved value stays. Whether it moved.
    pub fn follow_applied_version(&mut self) -> bool {
        let Some(applied) = crate::patch::applied_version_cached(&self.main_ffxi_dir()) else { return false };
        match (crate::patch::version_key(&applied), crate::patch::version_key(&self.client_version)) {
            (Some(a), Some(saved)) if a > saved => {
                log::info!("client version {} -> {applied} (game files patched)", self.client_version);
                self.client_version = applied;
                true
            }
            _ => false,
        }
    }

    /// The servers logged in to, most recent first.
    pub fn servers(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for l in &self.logins {
            if !out.iter().any(|s| same_server(s, &l.server)) {
                out.push(l.server.clone());
            }
        }
        out
    }

    /// The accounts logged in with on a server, most recent first.
    pub fn accounts(&self, server: &str) -> Vec<String> {
        self.logins.iter().filter(|l| same_server(&l.server, server)).map(|l| l.username.clone()).collect()
    }

    /// The saved login for a server and account; with no account, the server's most recent.
    pub fn saved_login(&self, server: &str, username: Option<&str>) -> Option<&SavedLogin> {
        self.logins.iter().find(|l| same_server(&l.server, server) && username.is_none_or(|u| l.username == u))
    }

    /// Makes a saved login the form's: its server, account, PlayOnline ID, Remember password and sealed passwords,
    /// Trust this computer and the token.
    pub fn use_login(&mut self, l: &SavedLogin) {
        self.server = l.server.clone();
        self.username = l.username.clone();
        self.pol_id = l.pol_id.clone();
        self.remember_password = l.remember_password;
        self.saved_password = l.saved_password.clone();
        self.trust_computer = l.trust_computer;
        self.trust_token = l.trust_token.clone();
    }

    /// The saved login for a server and account (outer spaces aside), to change.
    pub fn saved_login_mut(&mut self, server: &str, username: &str) -> Option<&mut SavedLogin> {
        let username = username.trim();
        self.logins.iter_mut().find(|l| same_server(&l.server, server) && l.username == username)
    }

    /// A trust token for a server and account (sealed; empty: none): the form's when it is that login, and the saved
    /// login's.
    pub fn set_trust_token(&mut self, server: &str, username: &str, sealed: String) {
        if same_server(&self.server, server) && self.username.trim() == username.trim() {
            self.trust_token = sealed.clone();
        }
        if let Some(l) = self.saved_login_mut(server, username) {
            l.trust_token = sealed;
        }
    }

    /// The form's login, first in the lists (after a login that worked, or a change to its Remember password).
    pub fn remember_login(&mut self) {
        let (server, username) = (self.server.trim().to_string(), self.username.trim().to_string());
        // A newer client's fields of this login stay with it.
        let unknown = self
            .logins
            .iter()
            .find(|o| same_server(&o.server, &server) && o.username == username)
            .map(|o| o.unknown.clone())
            .unwrap_or_default();
        let l = SavedLogin {
            server,
            username,
            pol_id: self.pol_id.clone(),
            remember_password: self.remember_password,
            saved_password: self.saved_password.clone(),
            trust_computer: self.trust_computer,
            trust_token: self.trust_token.clone(),
            unknown,
        };
        self.logins.retain(|o| !(same_server(&o.server, &l.server) && o.username == l.username));
        self.logins.insert(0, l);
    }

    /// Drops a saved login (with its password); with no account, every login of the server.
    pub fn forget_login(&mut self, server: &str, username: Option<&str>) {
        self.logins.retain(|l| !(same_server(&l.server, server) && username.is_none_or(|u| l.username == u)));
        // The server's last login gone: its game folder too.
        if !self.logins.iter().any(|l| same_server(&l.server, server)) {
            self.server_game_dirs.remove(&server_key(server));
        }
    }

    /// The server's own game folder (the one holding "FINAL FANTASY XI"), if it has one.
    pub fn server_game_dir(&self, server: &str) -> Option<&std::path::Path> {
        self.server_game_dirs.get(&server_key(server)).map(PathBuf::as_path)
    }

    /// Gives the server its own game folder; none: `game_dir` again.
    pub fn set_server_game_dir(&mut self, server: &str, dir: Option<PathBuf>) {
        match dir {
            Some(d) => self.server_game_dirs.insert(server_key(server), d),
            None => self.server_game_dirs.remove(&server_key(server)),
        };
    }

    /// At login: the form's server's game folder (server_game_dirs, else `game_dir`) is the one ffxi_dir names from here
    /// on. Err: that folder has no game files left.
    pub fn enter_server_game_dir(&mut self) -> Result<(), String> {
        let dir = self.server_game_dir(&self.server).map(PathBuf::from);
        if let Some(d) = &dir
            && let Some(missing) = game_files_missing(&d.join("FINAL FANTASY XI"))
        {
            return Err(format!(
                "No game files in {} ({missing} missing), this server's game folder: choose another in Account > Game \
                 files.",
                d.display()
            ));
        }
        self.login_game_dir = dir;
        Ok(())
    }

    pub fn save(&self) -> Result<()> {
        let path = config_path();
        std::fs::create_dir_all(path.parent().unwrap())?;
        std::fs::write(path, serde_json::to_vec_pretty(self)?)?;
        Ok(())
    }

    /// The game files in use: this login's server's own folder (login_game_dir), else `game_dir`'s.
    pub fn ffxi_dir(&self) -> PathBuf {
        self.login_game_dir.as_ref().unwrap_or(&self.game_dir).join("FINAL FANTASY XI")
    }

    /// `game_dir`'s game files, whatever the login: the ones the updater patches and the first start installs.
    pub fn main_ffxi_dir(&self) -> PathBuf {
        self.game_dir.join("FINAL FANTASY XI")
    }

    /// A Config-tool value (registry name "0000".."0043").
    pub fn tool(&self, name: &str) -> u32 {
        self.tool.get(name).copied().or_else(|| TOOL_DEFAULTS.iter().find(|d| d.0 == name).map(|d| d.1)).unwrap_or(0)
    }

    /// Sets a Config-tool value; the default is not stored.
    pub fn set_tool(&mut self, name: &str, v: u32) {
        if TOOL_DEFAULTS.iter().any(|d| d.0 == name && d.1 == v) {
            self.tool.remove(name);
        } else {
            self.tool.insert(name.to_string(), v);
        }
    }

    /// The first start (no config file yet, so every setting is at its default) on a low-spec GPU
    /// (render::GpuClass): cheaper values, the changes as log lines. `window`: the window's size; `monitor`: its
    /// screen's, when known.
    /// - bump mapping 0017 off: FFXiMain's own default; per-pixel lighting is the costliest fill on these GPUs.
    /// - anisotropy 1 (retail samples without it). The frame limit keeps its default (300).
    /// - Draw Distance Retail (100) rather than Unlimited.
    /// - the background (0003 / 0004): half the window on a software rasterizer, three quarters on a GPU with a
    ///   window over 960 wide; the UI stays at the window's size.
    /// - a window larger than its screen (a 640x480 or 720x720 handheld) goes borderless at the screen's size.
    pub fn low_spec_defaults(
        &mut self,
        class: crate::render::GpuClass,
        window: [u32; 2],
        monitor: Option<[u32; 2]>,
    ) -> Vec<String> {
        use crate::render::GpuClass;
        let mut out = Vec::new();
        if class == GpuClass::Capable {
            return out;
        }
        self.set_tool("0017", 0);
        self.anisotropy = 1;
        self.draw_distance = 100;
        out.extend(["bump mapping off", "anisotropic filtering 1x", "draw distance Retail"].map(String::from));
        let mut window = window;
        // Already borderless: the scene's size is the screen's.
        if let Some(m) = monitor.filter(|_| self.window_mode() == 3) {
            window = m;
        }
        if let Some([mw, mh]) = monitor
            && (window[0] > mw || window[1] > mh)
            && self.window_mode() != 3
        {
            self.set_tool("0034", 3);
            window = [mw, mh];
            out.push(format!("borderless at the screen's {mw}x{mh}"));
        }
        let (num, den) = match class {
            GpuClass::Software => (1, 2),
            _ if window[0] > 960 => (3, 4),
            _ => (1, 1),
        };
        if num != den {
            self.set_tool("0003", (window[0] * num / den).max(320));
            self.set_tool("0004", (window[1] * num / den).max(240));
            out.push(format!("background {}x{}", self.tool("0003"), self.tool("0004")));
        }
        out
    }

    /// Window size (0001 / 0002).
    pub fn window_size(&self) -> [u32; 2] {
        [self.tool("0001"), self.tool("0002")].map(|v| v.clamp(320, 16384))
    }

    /// Window mode 0034: 0 full screen, 1 windowed, 2 borderless at the window size, 3 borderless at the
    /// desktop size.
    pub fn window_mode(&self) -> u32 {
        self.tool("0034").min(3)
    }

    /// The scene's size for a window of `window` pixels (0003 / 0004; 0 = the window's, not retail).
    pub fn background(&self, window: [u32; 2]) -> [u32; 2] {
        match [self.tool("0003"), self.tool("0004")] {
            [w, h] if w > 0 && h > 0 => [w.min(8192), h.min(8192)],
            _ => window,
        }
    }

    /// The UI layout size (0037 / 0038, 0 = the window's): laid out there and stretched to the window.
    pub fn ui_size(&self, window: [u32; 2]) -> [u32; 2] {
        match [self.tool("0037"), self.tool("0038")] {
            [w, h] if w >= 320 && h >= 240 => [w.min(window[0].max(320) * 4), h.min(window[1].max(240) * 4)],
            _ => window,
        }
    }

    /// Gamma base 0028 (an f32 in the DWORD, -1..1).
    pub fn gamma_base(&self) -> f32 {
        f32::from_bits(self.tool("0028")).clamp(-1.0, 1.0)
    }

    /// The frame limit in effect: FFXI_FRAME_LIMIT overrides the file (test runs), 0 = unlimited.
    pub fn frame_limit(&self) -> u32 {
        std::env::var("FFXI_FRAME_LIMIT").ok().and_then(|v| v.parse().ok()).unwrap_or(self.frame_limit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A capable GPU keeps every default; a low-spec one takes the cheaper values, a software rasterizer half the
    /// window, and a handheld screen smaller than the window goes borderless at its size.
    #[test]
    fn low_spec_defaults_on_first_start() {
        use crate::render::GpuClass;
        let mut c = Config::default();
        assert!(c.low_spec_defaults(GpuClass::Capable, [1280, 800], Some([1920, 1080])).is_empty());
        assert_eq!(c.tool, Config::default().tool);

        let mut c = Config::default();
        c.low_spec_defaults(GpuClass::LowSpec, [1280, 800], Some([1920, 1080]));
        assert_eq!((c.tool("0017"), c.anisotropy, c.frame_limit, c.draw_distance), (0, 1, 300, 100));
        assert_eq!((c.tool("0003"), c.tool("0004"), c.window_mode()), (960, 600, 1));

        let mut c = Config::default();
        c.low_spec_defaults(GpuClass::LowSpec, [1280, 800], Some([640, 480]));
        assert_eq!((c.window_mode(), c.tool("0003"), c.tool("0004")), (3, 0, 0));

        let mut c = Config::default();
        c.low_spec_defaults(GpuClass::Software, [1280, 800], None);
        assert_eq!((c.tool("0003"), c.tool("0004")), (640, 400));

        // Borderless already on a 720x720 screen: the background is worked out from the screen, not the saved window.
        let mut c = Config::default();
        c.set_tool("0034", 3);
        c.low_spec_defaults(GpuClass::LowSpec, [1280, 800], Some([720, 720]));
        assert_eq!((c.tool("0003"), c.tool("0004")), (0, 0));
    }

    /// 2026-11-16: Per Character turned off on Nine's RDM (on there, off everywhere else) left the mod off, the new
    /// "RDM" key never switched. Now the new key takes the state it had; other characters and jobs keep theirs.
    #[test]
    fn scope_change_keeps_the_state() {
        let mut m = ModRef { per_character: true, per_job: true, ..ModRef::new("hotbar", false) };
        m.switch(Some("Nameless-Nine"), Some("RDM"), true);
        m.set_scope(Some("Nameless-Nine"), Some("RDM"), false, true);
        assert_eq!(m.active(Some("Nameless-Nine"), Some("RDM")), Some(true));
        assert_eq!(m.active(Some("Asura-Tsetse"), Some("RDM")), Some(true));
        assert_eq!(m.active(Some("Nameless-Nine"), Some("WHM")), Some(false));
        // Both scopes off: the switch everybody follows takes it.
        m.set_scope(Some("Nameless-Nine"), Some("WHM"), false, false);
        assert!(!m.enabled && m.active(None, None) == Some(false));
        // A job not known yet: only the scope changes.
        m.set_scope(Some("Nameless-Nine"), None, false, true);
        assert!(m.per_job && !m.enabled);
    }

    /// A mod kept per job switches each job's; one never switched follows `enabled`; per character and job keys
    /// both; the job not known yet decides nothing.
    #[test]
    fn mod_scopes() {
        let mut m = ModRef::new("gearswap", true);
        assert_eq!(m.active(Some("W-Nine"), None), Some(true));
        m.per_job = true;
        assert_eq!(m.active(Some("W-Nine"), None), None);
        m.switch(Some("W-Nine"), Some("WAR"), false);
        assert_eq!(
            (m.active(Some("W-Nine"), Some("WAR")), m.active(Some("W-Nine"), Some("WHM"))),
            (Some(false), Some(true))
        );
        assert!(m.enabled && m.on.get("WAR") == Some(&false));
        m.per_character = true;
        assert_eq!(m.key(Some("W-Nine"), Some("WAR")).as_deref(), Some("W-Nine/WAR"));
        assert_eq!(m.active(Some("W-Nine"), Some("WAR")), Some(true));
        m.switch(Some("W-Nine"), Some("WAR"), false);
        assert_eq!(m.active(Some("W-Tsetse"), Some("WAR")), Some(true));
        // In the lobby (no character, no job) a scoped mod's switch is the one everybody follows; in game before the
        // job is known a Per Job one has nothing to switch.
        let mut lobby = ModRef { per_job: true, ..ModRef::new("dps", true) };
        assert!(!lobby.switch(Some("W-Nine"), None, false) && lobby.enabled && lobby.on.is_empty());
        assert!(lobby.switch(None, None, false) && !lobby.enabled && lobby.on.is_empty());
        // Without a scope the switch is `enabled`, as before; an old config's entry reads as unscoped.
        let mut plain = ModRef::new("clock", false);
        plain.switch(None, None, true);
        assert!(plain.enabled && plain.on.is_empty());
        let old: ModRef = serde_json::from_str(r#"{"name": "clock", "enabled": true}"#).unwrap();
        assert_eq!(old, ModRef::new("clock", true));
        assert_eq!(serde_json::to_string(&old).unwrap(), r#"{"name":"clock","enabled":true}"#);
    }

    /// A Menu Size step moves to the same step of a new window (the last there is, else the window's); any other
    /// size stays.
    #[test]
    fn ui_step_follows_the_window() {
        let ui_90 = ui_steps([1280, 800])[1].1;
        assert_eq!(ui_90, [1152, 720]);
        assert_eq!(ui_step_moved([1280, 800], [2560, 1440], ui_90), Some([2304, 1296]));
        // 600 lines (75 %) of 800; 640x480 has no steps of 512 lines.
        assert_eq!(ui_step_moved([1280, 800], [1920, 1080], [960, 600]), Some([1440, 810]));
        assert_eq!(ui_step_moved([1280, 800], [640, 480], [960, 600]), Some([0, 0]));
        assert_eq!(ui_step_moved([2560, 1440], [1280, 800], ui_steps([2560, 1440])[8].1), Some([832, 520]));
        assert_eq!(ui_step_moved([1280, 800], [1920, 1080], [1000, 700]), None);
        assert_eq!(ui_step_moved([1280, 800], [1920, 1080], [0, 0]), None);
    }

    /// After a patch the lobby gets the patched files' version; a newer or hand-written saved one stays.
    #[test]
    fn client_version_follows_the_applied_patch() {
        let base = std::env::temp_dir().join(format!("vana-config-version-{}", std::process::id()));
        let root = base.join("FINAL FANTASY XI");
        std::fs::create_dir_all(&root).unwrap();
        let mut c = Config { game_dir: base.clone(), client_version: "30261006_0".into(), ..Config::default() };
        assert!(!c.follow_applied_version() && c.client_version == "30261006_0");
        let stamp = |v: &str| {
            let text = format!(
                "file ROM/0/0.DAT {{\n30261006_0 1 1 1 30261006_0/Direct/ROM/0/0.DAT.slc 5\n{v} 2 2 2 {v}/Direct/ROM/0/0.DAT.slc 6\n}}\nend\n"
            );
            std::fs::write(root.join(crate::patch::STAMP_FILE), text).unwrap();
        };
        stamp("30261102_0");
        assert!(c.follow_applied_version());
        assert_eq!(c.client_version, "30261102_0");
        c.client_version = "30270101_0".into();
        assert!(!c.follow_applied_version() && c.client_version == "30270101_0");
        c.client_version = "custom".into();
        assert!(!c.follow_applied_version() && c.client_version == "custom");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// The first key or value of `a` that `b` lacks or changes (objects compared key by key, recursively).
    fn lost(a: &serde_json::Value, b: &serde_json::Value, at: &str) -> Option<String> {
        match (a, b) {
            (serde_json::Value::Object(a), serde_json::Value::Object(b)) => a.iter().find_map(|(k, v)| {
                b.get(k).map_or_else(|| Some(format!("{at}.{k} dropped")), |w| lost(v, w, &format!("{at}.{k}")))
            }),
            (serde_json::Value::Array(a), serde_json::Value::Array(b)) if a.len() == b.len() => {
                a.iter().zip(b).enumerate().find_map(|(i, (v, w))| lost(v, w, &format!("{at}[{i}]")))
            }
            _ => (a != b).then(|| format!("{at}: {a} became {b}")),
        }
    }

    /// The config as save writes it, read back (to_value would widen an f32: 0.33 to 0.33000001...).
    fn written(c: &Config) -> serde_json::Value {
        serde_json::from_slice(&serde_json::to_vec_pretty(c).unwrap()).unwrap()
    }

    fn kept(a: &serde_json::Value, b: &serde_json::Value) -> bool {
        lost(a, b, "").inspect(|l| eprintln!("lost: {l}")).is_none()
    }

    /// A newer client's fields, at the top and in a saved login, survive a load and a save.
    #[test]
    fn unknown_fields_kept() {
        let text = r#"{"server": "x", "username": "u", "future": {"a": [1, 2]}, "logins": [{"server": "x", "username": "u", "later": 7}]}"#;
        let mut c: Config = serde_json::from_str(text).unwrap();
        assert_eq!(c.unknown.get("future"), Some(&serde_json::json!({"a": [1, 2]})));
        c.remember_login();
        let out = written(&c);
        assert!(kept(&serde_json::from_str(text).unwrap(), &out), "{out}");
    }

    /// A server's game folder: named by any spelling of the server, used from its login on (not saved as in use), a
    /// folder without game files refused, and dropped with the server's last login.
    #[test]
    fn server_game_folder() {
        let base = std::env::temp_dir().join(format!("vana-serverdir-{}", std::process::id()));
        let own = base.join("own");
        std::fs::create_dir_all(own.join("FINAL FANTASY XI")).unwrap();
        let mut c = Config { game_dir: base.join("main"), server: " Catseye.example ".into(), ..Config::default() };
        c.username = "u".into();
        c.remember_login();
        c.set_server_game_dir("catseye.EXAMPLE", Some(own.clone()));
        assert_eq!(c.server_game_dir("Catseye.example"), Some(own.as_path()));
        assert!(c.enter_server_game_dir().is_err_and(|e| e.contains("No game files")));
        assert_eq!(c.ffxi_dir(), base.join("main").join("FINAL FANTASY XI"));
        std::fs::write(own.join("FINAL FANTASY XI").join("VTABLE.DAT"), b"").unwrap();
        assert!(c.enter_server_game_dir().is_err_and(|e| e.contains("FTABLE.DAT missing")));
        std::fs::write(own.join("FINAL FANTASY XI").join("FTABLE.DAT"), b"").unwrap();
        // The DATs without the DLL: refused too, the login's folder unchanged.
        assert!(c.enter_server_game_dir().is_err_and(|e| e.contains("FFXiMain.dll missing")));
        assert_eq!(c.ffxi_dir(), base.join("main").join("FINAL FANTASY XI"));
        std::fs::write(own.join("FINAL FANTASY XI").join("FFXiMain.dll"), b"").unwrap();
        assert_eq!(c.enter_server_game_dir(), Ok(()));
        assert_eq!(c.ffxi_dir(), own.join("FINAL FANTASY XI"));
        assert_eq!(c.main_ffxi_dir(), base.join("main").join("FINAL FANTASY XI"));
        let out = written(&c);
        assert!(out.get("login_game_dir").is_none() && out["server_game_dirs"]["catseye.example"].is_string(), "{out}");
        // Another server: game_dir's files again.
        c.server = "127.0.0.1".into();
        assert_eq!(c.enter_server_game_dir(), Ok(()));
        assert_eq!(c.ffxi_dir(), base.join("main").join("FINAL FANTASY XI"));
        c.forget_login("CATSEYE.example", Some("u"));
        assert!(c.server_game_dirs.is_empty());
        let _ = std::fs::remove_dir_all(&base);
    }

    /// The real config (when there is one) loses nothing through a load and a save (read only).
    #[test]
    fn real_config_round_trips() {
        let Ok(b) = std::fs::read(config_path()) else { return };
        let Ok(before) = serde_json::from_slice::<serde_json::Value>(&b) else { return };
        let c: Config = serde_json::from_slice(&b).expect("the config parses");
        assert!(kept(&before, &written(&c)));
    }

    /// Only a config copy (FFXI_CONFIG) moves the regime folder, so only then is the data dir's read as well.
    #[test]
    fn regime_moved_with_a_config_copy() {
        assert_eq!(super::regime_moved(false), None);
        assert_eq!(super::regime_moved(true), Some(super::data_dir().join("regime")));
    }

    #[test]
    fn expand_github_owner_repo_to_raw_url() {
        let u = super::expand_server_catalogue("arusiasotto/vana-server-catalogue-template", "mods.json").unwrap();
        assert_eq!(
            u,
            "https://raw.githubusercontent.com/arusiasotto/vana-server-catalogue-template/master/catalogue/mods.json"
        );
        let u = super::expand_server_catalogue("org/repo@main", "mods.json").unwrap();
        assert_eq!(u, "https://raw.githubusercontent.com/org/repo/main/catalogue/mods.json");
    }

    #[test]
    fn server_catalogue_url_for_repo_not_local_path() {
        let mut store = super::ServerCatalogues::default();
        store.set(
            "login:example:54030",
            super::ServerCatalogueEntry {
                repo: "arusiasotto/vana-server-catalogue-template".into(),
                ..Default::default()
            },
        );
        let url = store.url_for(&["login:example:54030".into()], "mods.json").unwrap();
        assert!(url.starts_with("https://raw.githubusercontent.com/"));
    }

    #[test]
    fn name_file_stays_in_its_folder() {
        assert_eq!(name_file("Steven"), "Steven.json");
        assert_eq!(name_file("../x"), "_2e2e2f78.json");
        assert_eq!(name_file("a/b\\c"), "_612f625c63.json");
        assert_eq!(name_file(""), "_.json");
        // Names that differ only in a replaced character keep separate files.
        assert_ne!(name_file("a/b"), name_file("a\\b"));
        assert_eq!(chat_history_path("../x").file_name().unwrap(), "_2e2e2f78.json");
        assert!(device_name("Con") && device_name("nul") && device_name("COM1") && device_name("Lpt9"));
        assert!(!device_name("Conan") && !device_name("Comx") && !device_name("Nine"));
    }
}
