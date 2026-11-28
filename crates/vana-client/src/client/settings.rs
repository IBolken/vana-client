//! Our Settings and Extras pages (not retail). Settings holds what retail set in the Windows "FINAL FANTASY XI
//! Config" tool before starting (registry names 0000..0043, read by FUN_10016c30) plus our display options;
//! Extras holds the gameplay additions (the add-ons' features), each off until turned on. Both are drawn as the
//! Config pages are (FUN_101144b0 over windowps 465: bullets, fontshp text, the buttons, markers and
//! sliders of conf2win / conf3win), at the pages' place in game and centred in the lobby. Both have several pages,
//! turned as miss00 turns its nations: red arrows (menu frames 25 / 26) at the top corners and the page's name beside
//! the left one (FUN_1022de70).

use super::game_ui::GameUi;
use crate::audio::Ui as Se;
use crate::config::{Config, FRAME_LIMITS};

/// What the pages edit (merged back into the config by the app).
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub tool: std::collections::BTreeMap<String, u32>,
    pub frame_limit: u32,
    pub anisotropy: u16,
    pub antialias: u32,
    pub grading: u32,
    pub upscaler: u32,
    pub upscale_quality: u32,
    pub upscale_sharpness: u32,
    pub neural: bool,
    pub draw_distance: u32,
    pub send_interval: u32,
    pub move_rate: u32,
    pub party_tp: bool,
    pub lamp_lights: bool,
    pub smooth_lights: bool,
    pub material_maps: u32,
    pub actor_shadows: u32,
    pub shadow_map: u32,
    pub ssao: bool,
    pub timers_dock: u32,
    pub minimap_dock: u32,
    pub minimap_size: u32,
    pub music: u32,
    pub effects: u32,
    pub retail_aspect: bool,
    pub monitor: String,
    pub gpu: String,
    pub cursor_size: u32,
    pub keys_hide_cursor: bool,
    pub modern_ui: bool,
    pub(crate) nameplates: super::nameplates::Mode,
    pub modern_scale: u32,
    pub modern_opacity: u32,
    /// The mod packs in priority order (the Mods page; config `mods`).
    pub mods: Vec<crate::config::ModRef>,
    /// UI Setup's Reset pressed: this character's modern panels go back to where they start; its From: the setup
    /// in SettingsUi::profiles copied in (neither kept).
    pub reset_places: bool,
    pub copy_ui: Option<usize>,
    /// A game controller read (config gamepad), and its sticks' dead zone in % of full (gamepad_deadzone).
    pub gamepad: bool,
    pub gamepad_dead: u32,
    /// Mouse drag camera speed in % (config mouse_camera_speed).
    pub mouse_camera_speed: u32,
}

impl Settings {
    pub fn of(c: &Config) -> Self {
        let pct = |v: f32| (v.clamp(0.0, 1.0) * 100.0).round() as u32;
        Self {
            tool: c.tool.clone(),
            frame_limit: c.frame_limit,
            anisotropy: c.anisotropy,
            antialias: c.antialias,
            grading: c.grading,
            upscaler: c.upscaler,
            upscale_quality: c.upscale_quality,
            upscale_sharpness: c.upscale_sharpness,
            neural: c.neural,
            draw_distance: c.draw_distance,
            send_interval: c.send_interval,
            move_rate: c.move_rate,
            party_tp: c.party_tp,
            lamp_lights: c.lamp_lights,
            smooth_lights: c.smooth_lights,
            material_maps: c.material_maps,
            actor_shadows: c.actor_shadows,
            shadow_map: c.shadow_map,
            ssao: c.ssao,
            timers_dock: c.timers_dock,
            minimap_dock: c.minimap_dock,
            minimap_size: c.minimap_size,
            // The game's volumes (Gameplay page, config 10 / 9; the lobby's 0xa8): set by the opener.
            music: 100,
            effects: 100,
            retail_aspect: c.retail_aspect,
            monitor: c.monitor.clone(),
            gpu: c.gpu.clone(),
            cursor_size: c.cursor_size,
            keys_hide_cursor: c.keys_hide_cursor,
            modern_ui: c.modern_ui,
            nameplates: c.nameplates,
            modern_scale: c.modern_scale,
            modern_opacity: pct(c.modern_opacity),
            mods: crate::modpack::merged(&c.mods, &crate::modpack::folders()),
            reset_places: false,
            copy_ui: None,
            gamepad: c.gamepad,
            gamepad_dead: (c.gamepad_deadzone * 100.0).round() as u32,
            mouse_camera_speed: c.mouse_camera_speed,
        }
    }

    pub fn store(&self, c: &mut Config) {
        c.monitor = self.monitor.clone();
        c.gpu = self.gpu.clone();
        c.tool = self.tool.clone();
        c.frame_limit = self.frame_limit;
        c.anisotropy = self.anisotropy;
        c.antialias = self.antialias;
        c.grading = self.grading;
        c.upscaler = self.upscaler;
        c.upscale_quality = self.upscale_quality;
        c.upscale_sharpness = self.upscale_sharpness;
        c.neural = self.neural;
        c.draw_distance = self.draw_distance;
        c.send_interval = self.send_interval;
        c.move_rate = self.move_rate;
        c.party_tp = self.party_tp;
        c.lamp_lights = self.lamp_lights;
        c.smooth_lights = self.smooth_lights;
        c.material_maps = self.material_maps;
        c.actor_shadows = self.actor_shadows;
        c.shadow_map = self.shadow_map;
        c.ssao = self.ssao;
        c.timers_dock = self.timers_dock;
        c.minimap_dock = self.minimap_dock;
        c.minimap_size = self.minimap_size;
        c.retail_aspect = self.retail_aspect;
        c.cursor_size = self.cursor_size;
        c.keys_hide_cursor = self.keys_hide_cursor;
        c.modern_ui = self.modern_ui;
        c.nameplates = self.nameplates;
        c.modern_scale = self.modern_scale;
        c.modern_opacity = self.modern_opacity as f32 / 100.0;
        c.mods = self.mods.clone();
        c.gamepad = self.gamepad;
        c.gamepad_deadzone = self.gamepad_dead as f32 / 100.0;
        c.mouse_camera_speed = self.mouse_camera_speed;
    }
}

/// Which page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Settings,
    Extras,
}

/// When a change shows.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum When {
    Now,
    NextZone,
    Restart,
}

#[derive(Clone, Copy, Debug)]
enum Val {
    Tool(&'static str),
    /// Width / height names; the choices are sizes.
    Size(&'static str, &'static str, Sizes),
    Gamma,
    FrameLimit,
    Aniso,
    Antialias,
    Grading,
    /// The upscaler and its quality in one: 0 off, 1..5 FSR at quality 0..4, 6 the external engine.
    Upscaler,
    UpscaleSharpness,
    /// Config `neural`: Unavailable (and left as it is) while upscale::neural_status says it cannot run.
    Neural,
    DrawDistance,
    SendRate,
    MoveRate,
    PartyTp,
    LampLights,
    SmoothLights,
    MaterialMaps,
    ActorShadows,
    ShadowMap,
    Ssao,
    TimersDock,
    MinimapDock,
    MinimapSize,
    Music,
    Effects,
    RetailAspect,
    CursorSize,
    KeysHideCursor,
    /// The monitor for full screen, from the list the app passes in.
    Monitor,
    /// The graphics adapter ("Default" then the app's list).
    Gpu,
    ModernUi,
    Nameplates,
    ModernScale,
    ModernOpacity,
    ResetPlaces,
    Gamepad,
    PadDeadZone,
    MouseCamSpeed,
    /// A Lua mod's declared setting: its row on the mod's page (docs/lua-mods.md 4.12).
    Mod(usize),
    /// A bundled mod's setting on one of our Extras tabs (`SettingsUi::tab_rows`).
    Tabbed(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Sizes {
    Window,
    Background,
    Ui,
}

struct SRow {
    label: &'static str,
    help: &'static str,
    val: Val,
    /// Named choices (value, label); empty for sizes and numbers. Up to three are buttons, more a slider.
    choices: &'static [(u32, &'static str)],
    when: When,
}

/// A row as the page uses it: a static table's, or a mod setting's.
#[derive(Clone)]
struct Row {
    label: String,
    help: String,
    val: Val,
    choices: Vec<(u32, String)>,
    when: When,
}

impl From<&SRow> for Row {
    fn from(r: &SRow) -> Self {
        Row {
            label: r.label.into(),
            help: r.help.into(),
            val: r.val,
            choices: r.choices.iter().map(|c| (c.0, c.1.to_string())).collect(),
            when: r.when,
        }
    }
}

/// A Lua mod's page on Extras: its declared settings that buttons and sliders can show.
#[derive(Clone, Debug)]
pub struct ModPage {
    pub id: String,
    pub name: String,
    pub rows: Vec<ModRow>,
}

/// A mod setting: its key, heading, help, the choices (label, value) and the one that holds.
#[derive(Clone, Debug)]
pub struct ModRow {
    pub key: String,
    pub label: String,
    pub help: String,
    pub choices: Vec<(String, serde_json::Value)>,
    pub at: usize,
    /// One of our Extras tabs it shows on (a bundled mod's, in the rows of the extra it replaces), at row `place`.
    pub tab: String,
    pub place: Option<usize>,
    pub place_modern: Option<usize>,
    /// The interface sound its value is an offset from, played as the value changes (manifest `preview_sound`).
    pub preview: Option<u32>,
    /// How it changes: from its choices, or edited (a text, colour or key setting: its one choice holds the value).
    pub edit: Edit,
}

/// How a mod setting changes. Only the Mods window edits; the Extras pages show the chosen ones.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Edit {
    #[default]
    Choice,
    /// `string`: typed.
    Text,
    /// `colour`: typed as #RRGGBB, or picked.
    Colour,
    /// `key`: the next key pressed (with its modifiers).
    Key,
}

const OFF_ON: &[(u32, &str)] = &[(1, "ON"), (0, "OFF")];

/// The Neural Rendering row's buttons past On / Off (client/neural.rs): use the DLL a game has, pick a file, open the
/// drop folder, and a button that only shows what is going on.
const NR_USE: u32 = 100;
const NR_PICK: u32 = 101;
const NR_FOLDER: u32 = 102;
const NR_BUSY: u32 = 103;

/// Why the model needs a file from the player (keep all three points: what it is, why we can't ship it, where it is).
const NR_NEEDS: &str = "Neural Rendering runs NVIDIA's DLSS 5 neural rendering network, which vana-client can't distribute: it reads the network's weights from a copy of NVIDIA's nvngx_dlssnr.dll you have (version 310.9.16 or 310.8.0). The DLL is never run. Games with DLSS 5 neural rendering include it.";

/// The Neural Rendering row as its state has it: its buttons and the help after the row's (the engine's sentences
/// as it wrote them). `modern`: the in-game file picker is offered.
fn neural_row(r: &mut Row, modern: bool) {
    use super::neural::State;
    let (state, found, scanning, restart, last) = super::neural::view();
    let on_off = || OFF_ON.iter().map(|c| (c.0, c.1.to_string())).collect::<Vec<_>>();
    let mb = |b: u64| format!("{:.1}", b as f64 / 1_000_000.0);
    let mut help = String::new();
    r.choices = match &state {
        State::Unavailable(e) => {
            help = format!(" Unavailable here: {}", sentence(e));
            vec![(NR_BUSY, "Unavailable".into())]
        }
        State::Absent => {
            help = " Turning it on downloads the engine (12 MB) from this release.".into();
            on_off()
        }
        // The classic page's buttons are narrow: short captions, the rest in the help.
        State::Downloading(done, all) if !modern => {
            help = format!(" Downloading the engine: {} of {} MB.", mb(*done), mb(*all));
            vec![(NR_BUSY, format!("{} / {} MB", mb(*done), mb(*all)))]
        }
        State::Downloading(done, all) => vec![(NR_BUSY, format!("Downloading {} of {} MB", mb(*done), mb(*all)))],
        State::NotInRelease => {
            help = " The engine is not in this release.".into();
            vec![(NR_BUSY, if modern { "Not in This Release" } else { "Not Here" }.into())]
        }
        State::NeedsDll => {
            // Shown: look again for a DLL dropped in (at most every few seconds).
            super::neural::scan_soon();
            help = format!(" {NR_NEEDS}");
            let mut c = Vec::new();
            if let Some(f) = found.first() {
                c.push((NR_USE, if modern { format!("Use the One in {}", f.game) } else { "Use It".into() }));
                if !modern {
                    help += &format!(" Use It: the one in {}.", f.game);
                }
                help += &format!(" {}", sentence(&f.note));
                if found.len() > 1 {
                    let others: Vec<&str> = found[1..].iter().map(|f| f.game.as_str()).collect();
                    help += &format!(" Also in: {}.", others.join(", "));
                }
            } else if scanning {
                help += " Looking in your Steam games...";
            }
            if modern {
                c.push((NR_PICK, "Choose File...".into()));
            }
            c.push((NR_FOLDER, "Open Folder".into()));
            help += &format!(
                " Or put the DLL (or a zip holding it) in {}: it is found there.",
                super::neural::drop_folder().display()
            );
            if let Some(why) = &last {
                help += &format!(" {}", sentence(why));
            }
            c
        }
        State::Making(f) if !modern => {
            help = " Making the model from the DLL.".into();
            vec![(NR_BUSY, format!("Model {:.0}%", f * 100.0))]
        }
        State::Making(f) => vec![(NR_BUSY, format!("Making the Model: {:.0}%", f * 100.0))],
        State::Ready(msg) => {
            if !msg.trim().is_empty() {
                help = format!(" {}", sentence(msg));
            }
            on_off()
        }
        State::Error(msg) => {
            help = format!(" {}", sentence(msg));
            vec![(NR_BUSY, "Not Ready".into())]
        }
    };
    if restart && matches!(state, State::Ready(_) | State::NeedsDll) {
        help += " Downloaded: restart vana-client to turn it on.";
    }
    r.help += &help;
}

/// A row of action buttons (neural_row's setup states), pressed rather than chosen.
fn actions(r: &Row) -> bool {
    matches!(r.val, Val::Neural) && r.choices.iter().any(|c| c.0 >= NR_USE)
}

/// `s` ending in a full stop.
fn sentence(s: &str) -> String {
    let s = s.trim();
    if s.ends_with(['.', '!', '?']) { s.to_string() } else { format!("{s}.") }
}
/// Interface Size: config::MODERN_SCALE in steps of 5.
const MODERN_SCALES: &[(u32, &str)] = &[
    (20, "20%"),
    (25, "25%"),
    (30, "30%"),
    (35, "35%"),
    (40, "40%"),
    (45, "45%"),
    (50, "50%"),
    (55, "55%"),
    (60, "60%"),
    (65, "65%"),
    (70, "70%"),
    (75, "75%"),
    (80, "80%"),
    (85, "85%"),
    (90, "90%"),
    (95, "95%"),
    (100, "100%"),
    (105, "105%"),
    (110, "110%"),
    (115, "115%"),
    (120, "120%"),
    (125, "125%"),
    (130, "130%"),
    (135, "135%"),
    (140, "140%"),
    (145, "145%"),
    (150, "150%"),
];

const fn row(
    label: &'static str,
    help: &'static str,
    val: Val,
    choices: &'static [(u32, &'static str)],
    when: When,
) -> SRow {
    SRow { label, help, val, choices, when }
}

const TABS: [&str; 12] = [
    "General",
    "Screen",
    "Textures",
    "Effects",
    "Sound",
    "Misc.",
    "Client",
    "Controls",
    "Graphics",
    "Upscaling",
    "DAT Packs",
    "Mods",
];
/// The DAT Packs and Mods pages (client/modsui.rs): their rows come from the mods folder, not a table.
const PACKS: usize = 10;
const MODS: usize = 11;
const EXTRA_TABS: [&str; 4] = ["Maps", "Timers", "Battle", "Misc."];

const NAMEPLATES: SRow = row(
    "Nameplates",
    "Replace overhead names with clickable nameplates. Shows health when known.",
    Val::Nameplates,
    super::nameplates::Mode::CHOICES,
    When::Now,
);

/// `in_game`: the volumes are the Gameplay page's there, so the Sound page leaves them out. `modern`: the minimap's and
/// the Timers' place and size are set by dragging them there, so those rows are left out.
fn rows(kind: Kind, tab: usize, in_game: bool, modern: bool) -> &'static [SRow] {
    use Val::*;
    use When::*;
    const GENERAL: &[SRow] = &[
        row(
            "Window Mode",
            "Full screen, a window, or a borderless window at your chosen size or the size of your desktop.",
            Tool("0034"),
            &[(0, "Full Screen"), (1, "Windowed"), (2, "Borderless"), (3, "Desktop")],
            Now,
        ),
        row(
            "MIP Mapping",
            "Uses smaller copies of textures on things far away, which stops distant ground and walls from shimmering.",
            Tool("0000"),
            OFF_ON,
            NextZone,
        ),
        row(
            "Gamma Base",
            "Overall brightness. The Gameplay page's red, green and blue brightness sliders are added on top.",
            Gamma,
            &[],
            Now,
        ),
    ];
    const SCREEN: &[SRow] = &[
        row("Resolution", "The size of the game window.", Size("0001", "0002", Sizes::Window), &[], Now),
        row("Monitor", "Which monitor the game opens on (not retail).", Monitor, &[], Now),
        row(
            "GPU",
            "Which graphics card draws the game. Default picks the faster one in laptops with two (not retail).",
            Gpu,
            &[],
            Restart,
        ),
        row(
            "Background",
            "How sharp the 3D world is drawn. Set it higher than the window for a sharper picture at a cost in speed, or lower for speed.",
            Size("0003", "0004", Sizes::Background),
            &[],
            Now,
        ),
        row(
            "Menu Size",
            "The size menus and text are drawn at before they are stretched to the window. Smaller numbers make menus bigger.",
            Size("0037", "0038", Sizes::Ui),
            &[],
            Now,
        ),
        row(
            "3D Aspect",
            "Window keeps the 3D world in proportion to the window. Config uses the shape set in the game's config tool, as retail does.",
            RetailAspect,
            &[(0, "Window"), (1, "Config")],
            Now,
        ),
        row(
            "Draw Distance",
            "How far away scenery, characters and effects still appear. Retail is the game's distance, the others reach farther (not retail).",
            DrawDistance,
            &[(100, "Retail"), (150, "1.5x"), (200, "2x"), (300, "3x"), (0, "Unlimited")],
            Now,
        ),
    ];
    const TEXTURES: &[SRow] = &[
        row(
            "Textures",
            "Texture quality. High and Low save video memory, Full is the sharpest.",
            Tool("0018"),
            &[(0, "High"), (1, "Low"), (2, "Full")],
            NextZone,
        ),
        row(
            "2-D Mapping",
            "Map quality. Compressed saves memory, Full is the sharpest.",
            Tool("0019"),
            &[(0, "Compressed"), (1, "Full")],
            NextZone,
        ),
        row(
            "Fonts",
            "Text quality. Higher is sharper.",
            Tool("0036"),
            &[(0, "Compressed"), (1, "Full"), (2, "High")],
            Restart,
        ),
        row(
            "Material Maps",
            "Gives textures bumps and shine from a material pack (installed beside the game as materials), lit by the sun, the moon and lamps. Higher makes the bumps deeper. Not retail.",
            MaterialMaps,
            &[(0, "Off"), (1, "Low"), (2, "Medium"), (3, "High")],
            NextZone,
        ),
    ];
    const EFFECTS: &[SRow] = &[
        row(
            "Lamp Lights",
            "Baked keeps the lamplight painted onto the walls, as retail. Real makes the lamps give off light (not retail).",
            LampLights,
            &[(0, "Baked"), (1, "Real")],
            Now,
        ),
        row(
            "Light Shading",
            "Retail lights the world from lamps at the corners of its triangles, cut off sharply at a light's reach. Smooth lights every pixel and fades the edge out (not retail).",
            SmoothLights,
            &[(0, "Retail"), (1, "Smooth")],
            Now,
        ),
        row(
            "Environment Animation",
            "Makes grass, trees and other plants sway. Smooth sways them more smoothly than Normal.",
            Tool("0011"),
            &[(0, "Off"), (1, "Normal"), (2, "Smooth")],
            Now,
        ),
        row(
            "Bump Mapping",
            "Gives some walls and floors a raised, textured look. Off also lights them a little differently.",
            Tool("0017"),
            OFF_ON,
            NextZone,
        ),
        row(
            "Graphics Stabilization",
            "Retail's fix for glitches on some old graphics cards. It only changes the moving shine some spells and effects put on characters. Leave it Off unless that shine looks broken.",
            Tool("0040"),
            OFF_ON,
            Now,
        ),
        row(
            "3D LCD Mode",
            "Draws the game for 3D screens that need two side-by-side pictures. Leave it Off on a normal screen.",
            Tool("0030"),
            OFF_ON,
            Now,
        ),
    ];
    const SOUND: &[SRow] = &[
        row("Sound", "Turns all sound on or off.", Tool("0007"), OFF_ON, Now),
        row(
            "Sound Effect Channels",
            "How many sound effects can play at the same time. More means fewer sounds are cut off.",
            Tool("0029"),
            &[
                (12, "12"),
                (13, "13"),
                (14, "14"),
                (15, "15"),
                (16, "16"),
                (17, "17"),
                (18, "18"),
                (19, "19"),
                (20, "20"),
            ],
            Now,
        ),
        row("Sound in Background", "Keeps playing sound while you are in another window.", Tool("0035"), OFF_ON, Now),
        // The title's one volume (lobby config 0xa8); in game the Gameplay page has them (rows left out there).
        row(
            "Music Volume",
            "Music volume at the title screen. In game, use the sliders on the Gameplay page.",
            Music,
            &[],
            Now,
        ),
        row(
            "Sound Effects Volume",
            "Sound effects volume at the title screen. In game, use the sliders on the Gameplay page.",
            Effects,
            &[],
            Now,
        ),
    ];
    const MISC: &[SRow] = &[
        row(
            "Hardware Mouse",
            "Uses your system's mouse pointer with the game's cursor images, instead of a cursor the game draws.",
            Tool("0021"),
            OFF_ON,
            Now,
        ),
        row(
            "Cursor Size",
            "How big the game's cursor is, when Hardware Mouse is Off. Auto makes it bigger in bigger windows (not retail).",
            CursorSize,
            &[(0, "Auto"), (100, "1x"), (150, "1.5x"), (200, "2x"), (300, "3x"), (400, "4x")],
            Now,
        ),
        row(
            "Keys Hide the Cursor",
            "On, as the game does, a key press hides the mouse cursor until the mouse moves. Off keeps it shown while you walk with the keys (not retail).",
            KeysHideCursor,
            OFF_ON,
            Now,
        ),
        row(
            "Opening Movie",
            "Plays the opening movie before the title screen. Any key skips it.",
            Tool("0022"),
            OFF_ON,
            Restart,
        ),
        row(
            "Simple Character Creation",
            "Shows flat pictures instead of 3D models during character creation.",
            Tool("0023"),
            OFF_ON,
            Now,
        ),
        row(
            "Screenshot Size",
            "Also saves each screenshot at your screen's size, in ffxiuser/screenshots.",
            Tool("0043"),
            OFF_ON,
            Now,
        ),
        row(
            "Send Rate",
            "How often the client sends to a private server, which answers each time: faster brings what happens around you sooner. A PlayOnline sign-in keeps the game's rate (not retail).",
            SendRate,
            &[(400, "Retail"), (200, "2x"), (100, "4x"), (50, "8x")],
            Now,
        ),
    ];
    const CLIENT: &[SRow] = &[
        row(
            "Frame Limit",
            "The most frames drawn each second. The game itself always runs at the same speed.",
            FrameLimit,
            &[],
            Now,
        ),
        row(
            "Anisotropic Filtering",
            "Keeps ground and walls sharp when you look at them at a slant. Higher is sharper.",
            Aniso,
            &[(1, "Off"), (2, "2x"), (4, "4x"), (8, "8x"), (16, "16x")],
            NextZone,
        ),
        row("Party TP", "Shows each member's TP in the party window.", PartyTp, OFF_ON, Now),
        row(
            "Interface",
            "Classic uses the game's windows. Modern uses the new windows where there is one (not retail).",
            ModernUi,
            &[(0, "Classic"), (1, "Modern")],
            Now,
        ),
        row("Interface Size", "How big the modern windows are (not retail).", ModernScale, MODERN_SCALES, Now),
        row(
            "Panel Opacity",
            "How see-through the modern windows' backgrounds are (not retail).",
            ModernOpacity,
            &[],
            Now,
        ),
        row(
            "UI Setup",
            "Each character and job keeps its modern windows. Reset puts this one's back where they started; From \
             copies another's places, modes and chat window settings. Pick one, then press Enter or click (not retail).",
            ResetPlaces,
            &[(0, "As Moved"), (1, "Reset")],
            Now,
        ),
    ];
    // Ours: the graphics options retail has no page for (a page holds 7 rows).
    const GRAPHICS: &[SRow] = &[
        row(
            "Character Shadows",
            "Retail gives characters the game's simple shadows. Real makes characters cast proper shadows from the sun and moon, and from lamps when Lamp Lights is Real (not retail).",
            ActorShadows,
            &[(0, "Retail"), (1, "Real")],
            Now,
        ),
        row(
            "Shadow Quality",
            "How sharp Real shadows are. Higher is sharper and uses more video memory (not retail).",
            ShadowMap,
            &[(1024, "Low"), (2048, "Medium"), (4096, "High")],
            Now,
        ),
        row(
            "Ambient Occlusion",
            "Adds soft shade in corners and creases of the world, so buildings look more solid (not retail).",
            Ssao,
            OFF_ON,
            Now,
        ),
        row(
            "Colour Grading",
            "Gives the 3D world a colour tint. Menus and text keep their colours (not retail).",
            Grading,
            &[(0, "Off"), (1, "Vivid"), (2, "Warm"), (3, "Cool"), (4, "Film")],
            Now,
        ),
        row(
            "Anti-aliasing",
            "Smooths jagged edges in the 3D world. Menus and text are left alone (not retail). For even smoother edges, set Background higher than the window.",
            Antialias,
            &[(0, "Off"), (1, "SMAA")],
            Now,
        ),
    ];
    // Ours: the upscaler and the neural rendering engine (render/upscale).
    const UPSCALING: &[SRow] = &[
        row(
            "Upscaling",
            "Draws the 3D world at a lower resolution and rebuilds the detail from the frames before (AMD FidelityFX Super Resolution 3.1). Quality draws at 67% of the window size, Balanced 59%, Performance 50%, Ultra Performance 33%; Native AA keeps the full size and only smooths edges. External hands the frames to an upscaling engine installed beside the game. Menus and text stay sharp (not retail).",
            Upscaler,
            &[
                (0, "Off"),
                (1, "FSR Native AA"),
                (2, "FSR Quality"),
                (3, "FSR Balanced"),
                (4, "FSR Performance"),
                (5, "FSR Ultra Perf."),
                (6, "External"),
            ],
            Now,
        ),
        row(
            "Upscaling Sharpness",
            "How much the upscaled picture is sharpened (AMD FidelityFX RCAS). Off leaves it soft (not retail).",
            UpscaleSharpness,
            &[(0, "Off"), (25, "25%"), (50, "50%"), (75, "75%"), (100, "100%")],
            Now,
        ),
        row(
            "Neural Rendering",
            "Runs a neural network over the 3D world each frame, before the upscaling. Costs a lot of GPU time (not retail).",
            Neural,
            OFF_ON,
            Now,
        ),
    ];
    // A page holds 7 rows; the controls' (the gamepad, mouse look) have theirs.
    const GAMEPAD: &[SRow] = &[
        row(
            "Gamepad",
            "Lets you play with a game controller. The button layout follows the game's pad config tool.",
            Gamepad,
            OFF_ON,
            Now,
        ),
        row(
            "Stick Dead Zone",
            "How far you must push a stick before it moves you. Raise it if you drift with the stick let go. 33% matches retail (not retail).",
            PadDeadZone,
            &[(15, "15%"), (20, "20%"), (25, "25%"), (33, "33%"), (40, "40%"), (50, "50%")],
            Now,
        ),
        row(
            "Mouse Camera Speed",
            "How fast the camera turns when you hold a mouse button and move the mouse. Lower it if the camera spins too fast. Controllers are not affected (not retail).",
            MouseCamSpeed,
            &[(25, "25%"), (50, "50%"), (75, "75%"), (100, "100%"), (150, "150%"), (200, "200%")],
            Now,
        ),
        row(
            "Movement Rate",
            "How many times a second your character moves and turns, with a stick or the keyboard: 30 as the game runs, or 60 as it does with a frame rate add-on (not retail).",
            MoveRate,
            &[(super::ground::MOVE_RATE_GAME, "30"), (super::ground::MOVE_RATE_TICK, "60")],
            Now,
        ),
    ];
    const MAPS: &[SRow] = &[
        row(
            "Minimap Position",
            "Puts the minimap in the top right, moving aside for open menus, or in the top left below the cast bar.",
            MinimapDock,
            &[(0, "Top Right"), (1, "Top Left")],
            Now,
        ),
        row("Minimap Size", "How big the minimap is.", MinimapSize, &[(0, "Small"), (1, "Medium"), (2, "Large")], Now),
    ];
    const TIMERS: &[SRow] = &[row(
        "Timers Position",
        "Docks the timers window on the left, on the right above the party list, or at the top.",
        TimersDock,
        &[(0, "Left"), (1, "Right"), (2, "Top")],
        Now,
    )];
    const TIMERS_MODERN: &[SRow] = &[];
    // The modern UI places the minimap and the timers as edge windows.
    const MAPS_MODERN: &[SRow] = &[];
    // A page holds 7 rows: what touches battle has its page.
    const EXTRA_BATTLE: &[SRow] = &[];
    const EXTRA_MISC: &[SRow] = &[];
    match kind {
        Kind::Extras if modern => {
            [MAPS_MODERN, TIMERS_MODERN, EXTRA_BATTLE, EXTRA_MISC].get(tab).copied().unwrap_or(&[])
        }
        Kind::Extras => [MAPS, TIMERS, EXTRA_BATTLE, EXTRA_MISC].get(tab).copied().unwrap_or(&[]),
        Kind::Settings if in_game && tab == 4 => &SOUND[..3],
        Kind::Settings if tab >= PACKS => &[],
        // UI Setup (the last Linux row) is a character's: in game only.
        Kind::Settings if !in_game && tab == 6 => &CLIENT[..CLIENT.len() - 1],
        Kind::Settings => {
            [GENERAL, SCREEN, TEXTURES, EFFECTS, SOUND, MISC, CLIENT, GAMEPAD, GRAPHICS, UPSCALING][tab.min(9)]
        }
    }
}

const RESOLUTIONS: [[u32; 2]; 17] = [
    [640, 480],
    [800, 600],
    [1024, 768],
    [1280, 720],
    [1280, 800],
    [1280, 1024],
    [1366, 768],
    [1440, 900],
    [1600, 900],
    [1680, 1050],
    [1920, 1080],
    [1920, 1200],
    [2560, 1080],
    [2560, 1440],
    [2560, 1600],
    [3440, 1440],
    [3840, 2160],
];

/// The Config pages' size (conf2win and its siblings, 366 x 296 at (16, 48)).
const W: f32 = 366.0;
/// The Background row's warning while real shadows are on (ours).
const WARNING: &str = "Real shadows affected. Performance will be affected.";
const H: f32 = 296.0;
/// A row's pitch: its heading, then its buttons or slider under it.
const PITCH: f32 = 34.0;
/// The rows a page shows at once (as the Mods page's list); a longer page scrolls, with the Config pages' bar.
const ROWS: usize = super::modsui::VISIBLE;
/// Button columns as conf2win (two 88-px) and conf3win (three 64-px) place them; a slider at the buttons' left.
const WIDE: [f32; 2] = [78.0, 190.0];
const NARROW: [f32; 3] = [78.0, 174.0, 270.0];
const SLIDER_X: f32 = 88.0;
/// Where buttons widened for their captions start.
const WIDE_X: f32 = 32.0;
const SLIDER_W: f32 = 192.0;
/// miss00's page arrows (children 9 / 10: menu frames 25 / 26, 18 x 9) and its page name (FUN_1022de70, game font).
const ARROWS: [f32; 2] = [9.0, 343.0];
const ARROW_Y: f32 = 11.0;
const NAME_XY: (f32, f32) = (60.0, 10.0);

pub struct SettingsUi {
    pub kind: Kind,
    pub s: Settings,
    /// Monitors as (name, "name  W x H") and GPU names, set by the app after opening.
    pub monitors: Vec<(String, String)>,
    pub gpus: Vec<String>,
    /// The other characters' and jobs' modern UI setups kept (client/uiconf.rs), for UI Setup's From.
    pub profiles: Vec<(String, String)>,
    /// In game: the character and job (once known) a Lua mod's switch kept per character or job is for.
    pub scope_at: Option<(String, Option<String>)>,
    /// UI Setup's stop picked but not done yet (0 As Moved, 1 Reset, then From each of `profiles`). Both replace this
    /// job's windows, so stepping the slider only picks: Enter, a click or letting go of a drag does it (ui_done).
    ui_pick: usize,
    /// The pick came from the mouse: done when its button is let go (mouse_up).
    ui_mouse: bool,
    /// The window's pixels when opened (size lists).
    window: [u32; 2],
    /// Drawn where the in-game Config pages are (else centred, over the lobby).
    pub in_game: bool,
    /// The page (Settings).
    tab: usize,
    /// The cursor's row: 0 the page name (paged pages), then the rows from 1; the column within it.
    row: usize,
    col: usize,
    /// The first row shown (0-based) on a page longer than ROWS: it follows the cursor (view_top) and the bar.
    top: std::cell::Cell<usize>,
    /// The first row as last drawn: the pointer hits the controls where they were seen, though a key or the wheel
    /// this frame has scrolled the page since.
    drawn: std::cell::Cell<Option<usize>>,
    /// A slider being edited (Enter, then Left / Right, as the Config pages' sliders).
    edit: bool,
    pub sounds: Vec<Se>,
    /// Changed since the app last took it.
    pub dirty: bool,
    /// A mod was installed or updated since the app last took it (its settings pages are rebuilt).
    pub installed: bool,
    /// The pointer is over a control (the hit cursor).
    pub hover: bool,
    /// The Mods page's archives and moves, opened the first time the page shows.
    pub mods_ui: Option<super::modsui::Mods>,
    /// The in-game file picker for Neural Rendering's DLL (modern UI), over the page while open.
    pub nr_browse: Option<super::modsui::Browse>,
    /// The folders in the mods folder that hold a Lua mod (the Mods page's; the rest are DAT packs).
    pub lua_names: std::collections::HashSet<String>,
    /// The modern DATs page's tab: 0 Installed, 1 Available.
    pub m_dat_tab: usize,
    /// The installed Lua mods' names by folder.
    pub lua_info: std::collections::HashMap<String, crate::modpack::LuaInfo>,
    /// The modern Mods page's cursor (stop, button) and a removal being asked (pack, Yes on the cursor).
    pub m_mods: (usize, usize),
    pub m_remove: Option<(usize, bool)>,
    /// Extras: the Lua mods' pages after ours, and their changes for the app to apply (mod, key, value).
    pub mod_pages: Vec<ModPage>,
    pub mod_changes: Vec<(String, String, serde_json::Value)>,
    /// Mods' settings shown on our Extras tabs: (mod, row).
    tab_rows: Vec<(String, ModRow)>,
    pub catalogue_keys: Vec<String>,
    /// Login host-port row for `catalogue_keys` (hostname or IP); not inferred from key shape.
    pub catalogue_login_key: String,
}

/// What a row's controls are.
enum Ctl {
    Buttons(usize),
    Slider,
}

impl SettingsUi {
    pub fn open(c: &Config, window: [u32; 2]) -> Self {
        Self::open_kind(c, window, Kind::Settings)
    }

    pub fn open_kind(c: &Config, window: [u32; 2], kind: Kind) -> Self {
        let mut s = Self {
            kind,
            s: Settings::of(c),
            monitors: Vec::new(),
            gpus: Vec::new(),
            profiles: Vec::new(),
            scope_at: None,
            ui_pick: 0,
            ui_mouse: false,
            window,
            in_game: false,
            tab: 0,
            row: 0,
            col: 0,
            top: std::cell::Cell::new(0),
            drawn: std::cell::Cell::new(None),
            edit: false,
            sounds: Vec::new(),
            dirty: false,
            installed: false,
            hover: false,
            mods_ui: None,
            nr_browse: None,
            m_mods: (0, 0),
            m_remove: None,
            mod_pages: Vec::new(),
            mod_changes: Vec::new(),
            tab_rows: Vec::new(),
            lua_names: crate::modpack::lua_folders(),
            m_dat_tab: 0,
            lua_info: crate::modpack::lua_info(),
            catalogue_keys: super::catalogue_cfg::catalogue_keys_for_cfg(c),
            catalogue_login_key: super::catalogue_cfg::login_key(c),
        };
        s.col = s.marked_col();
        // Not in tests: it loads the engine in the data folder.
        if kind == Kind::Settings && !cfg!(test) {
            super::neural::refresh(c.neural);
        }
        s
    }

    fn tabs(&self) -> Vec<String> {
        if self.kind == Kind::Extras {
            EXTRA_TABS.iter().map(|t| t.to_string()).chain(self.mod_pages.iter().map(|p| p.name.clone())).collect()
        } else {
            TABS.iter().map(|t| t.to_string()).collect()
        }
    }

    /// The mods' Extras pages: rows that name one of our tabs go there, the rest make the mod's page.
    pub fn set_mod_pages(&mut self, pages: Vec<ModPage>) {
        self.tab_rows.clear();
        self.mod_pages.clear();
        for mut p in pages {
            // Text, colour and key settings are the Mods window's: these pages have only choices.
            p.rows.retain(|r| r.edit == Edit::Choice);
            let (tabbed, own): (Vec<ModRow>, Vec<ModRow>) =
                p.rows.into_iter().partition(|r| EXTRA_TABS.contains(&r.tab.as_str()));
            self.tab_rows.extend(tabbed.into_iter().map(|r| (p.id.clone(), r)));
            if !own.is_empty() {
                p.rows = own;
                self.mod_pages.push(p);
            }
        }
        // The pages can shift under an open screen: the cursor stays on one that is there.
        self.tab = self.tab.min(self.tabs().len() - 1);
        self.row = self.row.min(self.row_count());
        self.col = self.col.min(self.cols(self.row).saturating_sub(1));
        self.drawn.set(None);
    }

    /// A mod's setting on our Extras tabs as a row.
    fn tab_row(&self, i: usize) -> Row {
        let r = &self.tab_rows[i].1;
        Row {
            label: r.label.clone(),
            help: r.help.clone(),
            val: Val::Tabbed(i),
            choices: r.choices.iter().enumerate().map(|(k, c)| (k as u32, c.0.clone())).collect(),
            when: When::Now,
        }
    }

    /// The Lua mod page on screen (Extras, past our pages).
    fn mod_page(&self) -> Option<&ModPage> {
        if self.kind != Kind::Extras {
            return None;
        }
        self.mod_pages.get(self.tab.checked_sub(EXTRA_TABS.len())?)
    }

    fn rows(&self) -> Vec<Row> {
        if let Some(p) = self.mod_page() {
            return p
                .rows
                .iter()
                .enumerate()
                .map(|(i, r)| Row {
                    label: r.label.clone(),
                    help: r.help.clone(),
                    val: Val::Mod(i),
                    choices: r.choices.iter().enumerate().map(|(k, c)| (k as u32, c.0.clone())).collect(),
                    when: When::Now,
                })
                .collect();
        }
        let mut out: Vec<Row> =
            rows(self.kind, self.tab, self.in_game, self.s.modern_ui).iter().map(Row::from).collect();
        // Mods' settings on this Extras tab, at their places.
        if self.kind == Kind::Extras
            && let Some(tab) = EXTRA_TABS.get(self.tab)
        {
            let mut mine: Vec<(usize, Row)> = self
                .tab_rows
                .iter()
                .enumerate()
                .filter(|(_, (_, r))| r.tab == *tab)
                .map(|(i, (_, r))| {
                    (
                        (if self.s.modern_ui { r.place_modern.or(r.place) } else { r.place }).unwrap_or(usize::MAX),
                        self.tab_row(i),
                    )
                })
                .collect();
            mine.sort_by_key(|m| m.0);
            for (place, r) in mine {
                out.insert(place.min(out.len()), r);
            }
        }
        for r in out.iter_mut().filter(|r| matches!(r.val, Val::Neural)) {
            neural_row(r, self.s.modern_ui);
        }
        out
    }

    fn ctl(r: &Row) -> Ctl {
        match r.val {
            Val::Size(..)
            | Val::Gamma
            | Val::FrameLimit
            | Val::ResetPlaces
            | Val::Monitor
            | Val::Gpu
            | Val::Music
            | Val::Effects
            | Val::ModernOpacity => Ctl::Slider,
            _ if r.choices.len() <= 3 => Ctl::Buttons(r.choices.len()),
            _ => Ctl::Slider,
        }
    }

    fn sizes(&self, k: Sizes) -> Vec<[u32; 2]> {
        let [w, h] = self.window;
        let scaled = |f: f32| [(w as f32 * f).round() as u32, (h as f32 * f).round() as u32];
        match k {
            Sizes::Window => RESOLUTIONS.to_vec(),
            // 0 = the window's; then scales of it and the tool's squares.
            Sizes::Background => {
                let mut v = vec![[0, 0], scaled(0.5), scaled(0.75), scaled(1.5), scaled(2.0)];
                v.extend([[512, 512], [1024, 1024], [2048, 2048], [4096, 4096]]);
                v
            }
            // The v5 tool: the window, then 95 %, 90 % ... while the height stays 512 or more.
            Sizes::Ui => {
                std::iter::once([0, 0]).chain(crate::config::ui_steps(self.window).into_iter().map(|s| s.1)).collect()
            }
        }
    }

    fn get(&self, v: Val) -> u32 {
        match v {
            Val::Tool(n) => self.tool_get(n),
            Val::Size(..) | Val::Gamma | Val::Monitor | Val::Gpu => 0,
            Val::FrameLimit => self.s.frame_limit,
            Val::Aniso => self.s.anisotropy as u32,
            Val::Antialias => self.s.antialias,
            Val::Grading => self.s.grading,
            Val::Upscaler if crate::render::upscale::status(1).is_err() => 0,
            Val::Upscaler => match self.s.upscaler {
                0 => 0,
                1 => 1 + self.s.upscale_quality.min(4),
                _ => 6,
            },
            Val::UpscaleSharpness => self.s.upscale_sharpness,
            Val::Neural => self.s.neural as u32,
            Val::DrawDistance => self.s.draw_distance,
            Val::SendRate => self.s.send_interval,
            Val::MoveRate => self.s.move_rate,
            Val::PartyTp => self.s.party_tp as u32,
            Val::ModernUi => self.s.modern_ui as u32,
            Val::Nameplates => self.s.nameplates as u32,
            Val::ModernScale => self.s.modern_scale,
            Val::ModernOpacity => self.s.modern_opacity,
            Val::ResetPlaces => self.s.reset_places as u32,
            Val::Gamepad => self.s.gamepad as u32,
            Val::PadDeadZone => self.s.gamepad_dead,
            Val::MouseCamSpeed => self.s.mouse_camera_speed,
            Val::LampLights => self.s.lamp_lights as u32,
            Val::SmoothLights => self.s.smooth_lights as u32,
            Val::MaterialMaps if !crate::material::gpu_supported() => 0,
            Val::MaterialMaps => self.s.material_maps,
            Val::ActorShadows => self.s.actor_shadows,
            Val::ShadowMap => self.s.shadow_map,
            Val::Ssao => self.s.ssao as u32,
            Val::TimersDock => self.s.timers_dock,
            Val::MinimapDock => self.s.minimap_dock,
            Val::MinimapSize => self.s.minimap_size,
            Val::Music => self.s.music,
            Val::Effects => self.s.effects,
            Val::RetailAspect => self.s.retail_aspect as u32,
            Val::CursorSize => self.s.cursor_size,
            Val::KeysHideCursor => self.s.keys_hide_cursor as u32,
            Val::Mod(i) => self.mod_page().and_then(|p| p.rows.get(i)).map_or(0, |r| r.at as u32),
            Val::Tabbed(i) => self.tab_rows.get(i).map_or(0, |r| r.1.at as u32),
        }
    }

    /// A Neural Rendering button (neural_row): On fetches the engine when it is missing.
    fn neural_do(&mut self, x: u32) {
        match x {
            0 => self.s.neural = false,
            1 => {
                if super::neural::turn_on() {
                    self.s.neural = true;
                }
            }
            NR_USE => {
                if let Some(f) = super::neural::view().1.first() {
                    super::neural::make_model(f.path.clone());
                }
            }
            NR_PICK => self.nr_browse = Some(super::modsui::Browse::open_dll()),
            NR_FOLDER => super::neural::open_drop_folder(),
            _ => {}
        }
    }

    /// The DLL picker's entry `k` taken: a folder opened, or the file the model is made from.
    pub fn nr_pick(&mut self, k: usize) {
        let Some(b) = self.nr_browse.as_mut() else { return };
        b.cursor = k.min(b.entries.len().saturating_sub(1));
        if let Some(path) = b.enter() {
            self.nr_browse = None;
            super::neural::make_model(path);
        }
    }

    fn set(&mut self, v: Val, x: u32) {
        match v {
            Val::Tool(n) => self.tool_set(n, x),
            Val::Aniso => self.s.anisotropy = x as u16,
            Val::Antialias => self.s.antialias = x,
            Val::Grading => self.s.grading = x,
            Val::Upscaler if x != 0 && crate::render::upscale::status(if x == 6 { 2 } else { 1 }).is_err() => {}
            Val::Upscaler => match x {
                0 => self.s.upscaler = 0,
                1..=5 => (self.s.upscaler, self.s.upscale_quality) = (1, x - 1),
                _ => self.s.upscaler = 2,
            },
            Val::UpscaleSharpness => self.s.upscale_sharpness = x,
            Val::Neural => self.neural_do(x),
            Val::DrawDistance => self.s.draw_distance = x,
            Val::SendRate => self.s.send_interval = x,
            Val::MoveRate => self.s.move_rate = x,
            Val::PartyTp => self.s.party_tp = x != 0,
            Val::ModernUi => self.s.modern_ui = x != 0,
            Val::Nameplates => self.s.nameplates = super::nameplates::Mode::from_setting(x),
            Val::ModernScale => self.s.modern_scale = x,
            Val::ModernOpacity => self.s.modern_opacity = x,
            Val::ResetPlaces => self.s.reset_places = x != 0,
            Val::Gamepad => self.s.gamepad = x != 0,
            Val::PadDeadZone => self.s.gamepad_dead = x,
            Val::MouseCamSpeed => self.s.mouse_camera_speed = x,
            Val::LampLights => self.s.lamp_lights = x != 0,
            Val::SmoothLights => self.s.smooth_lights = x != 0,
            Val::MaterialMaps if !crate::material::gpu_supported() => {}
            Val::MaterialMaps => self.s.material_maps = x,
            Val::ActorShadows => self.s.actor_shadows = x,
            Val::ShadowMap => self.s.shadow_map = x,
            Val::Ssao => self.s.ssao = x != 0,
            Val::TimersDock => self.s.timers_dock = x,
            Val::MinimapDock => self.s.minimap_dock = x,
            Val::MinimapSize => self.s.minimap_size = x,
            Val::RetailAspect => self.s.retail_aspect = x != 0,
            Val::CursorSize => self.s.cursor_size = x,
            Val::KeysHideCursor => self.s.keys_hide_cursor = x != 0,
            Val::Tabbed(i) => {
                if let Some((id, r)) = self.tab_rows.get_mut(i)
                    && let Some(c) = r.choices.get(x as usize)
                    && r.at != x as usize
                {
                    r.at = x as usize;
                    self.mod_changes.push((id.clone(), r.key.clone(), c.1.clone()));
                }
            }
            Val::Mod(i) => {
                let Some(k) = self.tab.checked_sub(EXTRA_TABS.len()) else { return };
                if let Some(p) = self.mod_pages.get_mut(k)
                    && let Some(r) = p.rows.get_mut(i)
                    && let Some(c) = r.choices.get(x as usize)
                    && r.at != x as usize
                {
                    r.at = x as usize;
                    self.mod_changes.push((p.id.clone(), r.key.clone(), c.1.clone()));
                }
            }
            _ => {}
        }
    }

    fn tool_get(&self, n: &str) -> u32 {
        self.s
            .tool
            .get(n)
            .copied()
            .or_else(|| crate::config::TOOL_DEFAULTS.iter().find(|d| d.0 == n).map(|d| d.1))
            .unwrap_or(0)
    }

    fn tool_set(&mut self, n: &str, x: u32) {
        if crate::config::TOOL_DEFAULTS.iter().any(|d| d.0 == n && d.1 == x) {
            self.s.tool.remove(n);
        } else {
            self.s.tool.insert(n.to_string(), x);
        }
    }

    /// A slider row's stops and the one it is at.
    fn stops(&self, r: &Row) -> (usize, usize) {
        let pos = |list: &[u32], cur: u32| list.iter().position(|&x| x == cur).unwrap_or(0);
        match r.val {
            Val::Size(a, b, k) => {
                let list = self.sizes(k);
                let cur = [self.tool_get(a), self.tool_get(b)];
                (list.len(), list.iter().position(|&x| x == cur).unwrap_or(0))
            }
            Val::Gamma => {
                (21, ((f32::from_bits(self.tool_get("0028")) + 1.0) * 10.0).round().clamp(0.0, 20.0) as usize)
            }
            Val::FrameLimit => (FRAME_LIMITS.len(), pos(&FRAME_LIMITS, self.s.frame_limit)),
            Val::Monitor => {
                (self.monitors.len().max(1), self.monitors.iter().position(|m| m.0 == self.s.monitor).unwrap_or(0))
            }
            Val::Gpu => (self.gpus.len() + 1, self.gpus.iter().position(|g| *g == self.s.gpu).map_or(0, |i| i + 1)),
            // As Moved, Reset, then From each kept setup (the pick, not done yet).
            Val::ResetPlaces => (self.profiles.len() + 2, self.ui_pick),
            Val::Music => (21, (self.s.music / 5) as usize),
            Val::Effects => (21, (self.s.effects / 5) as usize),
            Val::ModernOpacity => (19, (self.s.modern_opacity.clamp(10, 100) / 5 - 2) as usize),
            v => {
                let list: Vec<u32> = r.choices.iter().map(|c| c.0).collect();
                (list.len(), pos(&list, self.get(v)))
            }
        }
    }

    /// Moves a slider row to stop `i`.
    fn set_stop(&mut self, r: &Row, i: usize) {
        let before = self.s.clone();
        match r.val {
            Val::Size(a, b, k) => {
                let list = self.sizes(k);
                let [x, y] = list[i.min(list.len() - 1)];
                let (old, ui) = ([self.tool_get(a), self.tool_get(b)], [self.tool_get("0037"), self.tool_get("0038")]);
                self.tool_set(a, x);
                self.tool_set(b, y);
                // A new Resolution resizes the window unless it is borderless at the desktop's size (0034 = 3): a Menu
                // Size step keeps its share of the window, and the lists follow the new size.
                if k == Sizes::Window && self.tool_get("0034") != 3 {
                    let moved = |from| crate::config::ui_step_moved(from, [x, y], ui);
                    if let Some([w, h]) = moved(self.window).or_else(|| moved(old)) {
                        self.tool_set("0037", w);
                        self.tool_set("0038", h);
                    }
                    self.window = [x, y];
                }
            }
            Val::Gamma => {
                let g = ((i.min(20) as f32 - 10.0) / 10.0 * 10.0).round() / 10.0;
                self.tool_set("0028", if g == 0.0 { 0 } else { g.to_bits() });
            }
            Val::FrameLimit => self.s.frame_limit = FRAME_LIMITS[i.min(FRAME_LIMITS.len() - 1)],
            Val::Monitor => {
                if let Some(m) = self.monitors.get(i) {
                    self.s.monitor = m.0.clone();
                }
            }
            Val::Gpu => {
                self.s.gpu = if i == 0 { String::new() } else { self.gpus.get(i - 1).cloned().unwrap_or_default() }
            }
            Val::ResetPlaces => self.ui_pick = i.min(self.profiles.len() + 1),
            Val::Music => self.s.music = (i as u32 * 5).min(100),
            Val::Effects => self.s.effects = (i as u32 * 5).min(100),
            Val::ModernOpacity => self.s.modern_opacity = ((i as u32 + 2) * 5).clamp(10, 100),
            v => {
                if let Some(c) = r.choices.get(i) {
                    self.set(v, c.0);
                }
            }
        }
        if self.s != before {
            self.dirty = true;
        }
    }

    /// The row's value as a slider shows it.
    fn shown(&self, r: &Row) -> String {
        match r.val {
            Val::Size(a, b, _) => match [self.tool_get(a), self.tool_get(b)] {
                [0, _] | [_, 0] => "Window".into(),
                [x, y] => format!("{x}x{y}"),
            },
            Val::Gamma => format!("{:+.1}", f32::from_bits(self.tool_get("0028"))),
            Val::FrameLimit if self.s.frame_limit == 0 => "Unlimited".into(),
            Val::FrameLimit => format!("{}", self.s.frame_limit),
            Val::Music => format!("{}%", self.s.music),
            Val::Effects => format!("{}%", self.s.effects),
            Val::ModernOpacity => format!("{}%", self.s.modern_opacity),
            Val::Monitor => self
                .monitors
                .iter()
                .find(|m| m.0 == self.s.monitor)
                .or(self.monitors.first())
                .map_or_else(|| "Default".into(), |m| m.0.clone()),
            // A pick not done yet asks.
            Val::ResetPlaces => match self.ui_pick {
                0 => "As Moved".into(),
                1 => "Reset?".into(),
                k => self.profiles.get(k - 2).map_or_else(
                    || "As Moved".into(),
                    |p| format!("From {}?", super::uiconf::label(&self.profiles, p)),
                ),
            },
            Val::Gpu if self.s.gpu.is_empty() => "Default".into(),
            // The name without the driver's part ("AMD Radeon RX 6800 XT (RADV NAVI21)").
            Val::Gpu => self.s.gpu.split(" (").next().unwrap_or_default().to_string(),
            v => {
                let x = self.get(v);
                r.choices.iter().find(|c| c.0 == x).map_or(x.to_string(), |c| c.1.to_string())
            }
        }
    }

    /// The column of a buttons row whose choice holds (the cursor's start on it).
    fn marked_col(&self) -> usize {
        if self.on_mods() {
            return self.mods_marked();
        }
        let Some(r) = self.row.checked_sub(1).and_then(|i| self.rows().get(i).cloned()) else { return 0 };
        match Self::ctl(&r) {
            Ctl::Buttons(_) => r.choices.iter().position(|c| c.0 == self.get(r.val)).unwrap_or(0),
            Ctl::Slider => 0,
        }
    }

    fn cols(&self, row: usize) -> usize {
        if self.on_mods() {
            return self.mods_cols(row);
        }
        match row.checked_sub(1).and_then(|i| self.rows().get(i).cloned()) {
            None => 1,
            Some(r) => match Self::ctl(&r) {
                Ctl::Buttons(n) => n,
                Ctl::Slider => 1,
            },
        }
    }

    /// Turns the page by `d`, the cursor kept on its row where the page shows it at its top; a slider being edited
    /// lets go.
    fn turn(&mut self, d: i32) {
        self.edit = false;
        self.tab = (self.tab as i32 + d).rem_euclid(self.tabs().len() as i32) as usize;
        let shown = if self.on_mods() {
            let keys = self.catalogue_keys.clone();
            let m = self.mods_ui.get_or_insert_with(|| super::modsui::Mods::open(keys));
            // An install's failure belongs to the page it was asked on; DAT Packs and Mods share the list's top.
            (m.error, m.top) = (None, 0);
            super::modsui::VISIBLE
        } else {
            ROWS
        };
        // Turning the page starts the next at its top.
        self.row = self.row.min(self.row_count()).min(shown);
        self.col = self.marked_col();
        self.top.set(0);
        self.drawn.set(None);
        self.sounds.push(Se::Cursor);
    }

    /// Enter on the cursor's control.
    fn enter(&mut self) {
        if self.on_mods() {
            return self.mods_enter();
        }
        let Some(r) = self.row.checked_sub(1).and_then(|i| self.rows().get(i).cloned()) else { return };
        match Self::ctl(&r) {
            Ctl::Buttons(_) => {
                let before = self.s.clone();
                if let Some(c) = r.choices.get(self.col) {
                    self.set(r.val, c.0);
                }
                self.dirty |= self.s != before;
                self.sounds.push(Se::Select);
            }
            Ctl::Slider => {
                self.edit = true;
                self.sounds.push(Se::Select);
            }
        }
    }

    /// A key; returns true when the page closes (Escape). Left / Right move between a row's buttons; on the page name
    /// (a stop of ours above the rows) or a slider row, or with Ctrl / Alt (the lists' page modifier), they turn the
    /// page.
    #[cfg(test)]
    pub fn key(&mut self, key: egui::Key) -> bool {
        self.key_mod(key, false)
    }

    /// Shift+Tab (the pad's LB): the previous tab.
    pub fn tab_back(&mut self) {
        self.sounds.clear();
        self.turn(-1);
    }

    pub fn key_mod(&mut self, key: egui::Key, page_mod: bool) -> bool {
        self.sounds.clear();
        if self.on_mods() {
            return self.mods_key(key, page_mod);
        }
        if self.edit {
            let Some(r) = self.row.checked_sub(1).and_then(|i| self.rows().get(i).cloned()) else {
                self.edit = false;
                return false;
            };
            let (n, i) = self.stops(&r);
            match key {
                egui::Key::ArrowRight if i + 1 < n => self.set_stop(&r, i + 1),
                egui::Key::ArrowLeft if i > 0 => self.set_stop(&r, i - 1),
                egui::Key::Enter | egui::Key::Escape => {
                    self.edit = false;
                    self.sounds.push(if key == egui::Key::Enter { Se::Select } else { Se::Cancel });
                    if matches!(r.val, Val::ResetPlaces) {
                        if key == egui::Key::Enter {
                            self.ui_done();
                        } else {
                            self.ui_pick = 0;
                        }
                    }
                }
                _ => {}
            }
            return false;
        }
        let span = self.rows().len() + 1;
        match key {
            egui::Key::ArrowDown | egui::Key::ArrowUp => {
                let d = if key == egui::Key::ArrowDown { 1 } else { span - 1 };
                self.row = (self.row + d) % span;
                self.col = self.marked_col().min(self.cols(self.row) - 1);
                self.sounds.push(Se::Cursor);
            }
            egui::Key::ArrowLeft | egui::Key::ArrowRight => {
                let c = self.cols(self.row);
                let d = if key == egui::Key::ArrowRight { 1 } else { -1 };
                if c > 1 && !page_mod {
                    self.col = (self.col as i32 + d).rem_euclid(c as i32) as usize;
                    self.sounds.push(Se::Cursor);
                } else {
                    self.turn(d);
                }
            }
            egui::Key::Enter => self.enter(),
            egui::Key::Tab => self.turn(1),
            egui::Key::Escape => return true,
            _ => {}
        }
        false
    }

    /// The page's top left.
    fn origin(&self, gu: &GameUi, sw: f32, sh: f32) -> (f32, f32) {
        if self.in_game
            && let Some(p) = gu.window_xy("menu    conf2win", sw, sh)
        {
            return p;
        }
        (((sw - W) / 2.0).round(), ((sh - H) / 2.0).round())
    }

    /// The first heading, under the arrows (miss00 starts its rows at y 40).
    const TOP: f32 = 36.0;

    /// The page arrows' rects relative to the page (a little larger than the sprites, for the pointer).
    fn arrow_rects(&self) -> [[f32; 4]; 2] {
        ARROWS.map(|x| [x - 4.0, ARROW_Y - 4.0, 26.0, 17.0])
    }

    /// The shown rows' controls relative to the page, (row, col, rect), the page scrolled to keep the cursor in view.
    fn controls(&self) -> Vec<(usize, usize, [f32; 4])> {
        if self.on_mods() {
            return self.mods_controls(self.mods_top());
        }
        self.controls_at(self.view_top())
    }

    /// The controls of the rows shown from `top`.
    fn controls_at(&self, top: usize) -> Vec<(usize, usize, [f32; 4])> {
        let mut out = Vec::new();
        for (i, r) in self.rows().iter().enumerate().skip(top).take(ROWS) {
            let y = Self::TOP + PITCH * (i - top) as f32 + 14.0;
            // conf2win's two 88-px and conf3win's three 64-px columns; a caption that does not fit (12 px of the
            // button are its ends) lays the row out from the bullets' column, each button as wide as its caption.
            let widths: Vec<f32> =
                r.choices.iter().map(|c| (super::super::render::screens::label_width(&c.1) + 12.0).ceil()).collect();
            let need = widths.iter().copied().fold(0.0, f32::max);
            match Self::ctl(r) {
                Ctl::Buttons(n) if n <= 2 && need <= 88.0 => {
                    for (c, x) in WIDE.iter().enumerate().take(n) {
                        out.push((i + 1, c, [*x, y, 88.0, 16.0]));
                    }
                }
                Ctl::Buttons(n) if n == 3 && need <= 64.0 => {
                    for (c, x) in NARROW.iter().enumerate().take(n) {
                        out.push((i + 1, c, [*x, y, 64.0, 16.0]));
                    }
                }
                Ctl::Buttons(n) => {
                    for (c, b) in Self::fit_row(&widths[..n.min(widths.len())]).into_iter().enumerate() {
                        out.push((i + 1, c, [b.0, y, b.1, 16.0]));
                    }
                }
                Ctl::Slider => out.push((i + 1, 0, [SLIDER_X, y, SLIDER_W, 16.0])),
            }
        }
        out
    }

    /// A row of buttons too wide for the columns, as (x, width): each at least 64 px and as wide as its caption, 8 px
    /// apart from the bullets' column; a row that would pass the scroll bar's column has its gaps, then its buttons,
    /// narrowed to fit.
    fn fit_row(widths: &[f32]) -> Vec<(f32, f32)> {
        let n = widths.len();
        if n == 0 {
            return Vec::new();
        }
        let room = W - 16.0 - WIDE_X;
        let mut ws: Vec<f32> = widths.iter().map(|w| w.max(64.0)).collect();
        let sum: f32 = ws.iter().sum();
        let gaps = (n - 1) as f32;
        let gap = if gaps > 0.0 { ((room - sum) / gaps).floor().clamp(2.0, 8.0) } else { 0.0 };
        let over = sum + gap * gaps - room;
        if over > 0.0 {
            let k = (sum - over) / sum;
            ws.iter_mut().for_each(|w| *w = (*w * k).floor());
        }
        let mut x = WIDE_X;
        ws.into_iter()
            .map(|w| {
                let b = (x, w);
                x += w + gap;
                b
            })
            .collect()
    }

    /// The pointer: controls follow it; a click is Enter, on a slider it sets the stop under the pointer.
    pub fn pointer(&mut self, gu: &GameUi, p: (f32, f32), moved: bool, clicked: bool, sw: f32, sh: f32) {
        self.sounds.clear();
        self.hover = false;
        let (x, y) = self.origin(gu, sw, sh);
        if let Some(k) = self
            .arrow_rects()
            .iter()
            .position(|r| p.0 >= x + r[0] && p.1 >= y + r[1] && p.0 < x + r[0] + r[2] && p.1 < y + r[1] + r[3])
        {
            self.hover = true;
            if clicked {
                self.edit = false;
                self.turn(if k == 0 { -1 } else { 1 });
            }
            return;
        }
        if self.on_mods() && self.mods_ui.as_ref().is_some_and(|m| m.held.is_some()) {
            return;
        }
        let shown = match self.drawn.get() {
            Some(t) if self.on_mods() => self.mods_controls(t),
            Some(t) => self.controls_at(t),
            None => self.controls(),
        };
        let hit = shown
            .into_iter()
            .find(|(_, _, r)| p.0 >= x + r[0] && p.1 >= y + r[1] && p.0 < x + r[0] + r[2] && p.1 < y + r[1] + r[3]);
        let Some((row, col, r)) = hit else { return };
        self.hover = true;
        if (moved || clicked) && (row, col) != (self.row, self.col) && !self.edit {
            self.row = row;
            self.col = col;
            self.sounds.push(Se::Cursor);
        }
        if !clicked {
            return;
        }
        if let Some(rw) = self.rows().get(row - 1).cloned()
            && matches!(Self::ctl(&rw), Ctl::Slider)
        {
            let (n, _) = self.stops(&rw);
            let f = ((p.0 - x - r[0]) / r[2]).clamp(0.0, 1.0);
            self.set_stop(&rw, (f * (n - 1) as f32).round() as usize);
            if matches!(rw.val, Val::ResetPlaces) {
                self.ui_done();
            }
            self.edit = false;
            self.sounds.push(Se::Select);
            return;
        }
        self.enter();
    }

    /// Draws the page; returns its rect.
    pub fn draw(&self, gu: &mut GameUi, sw: f32, sh: f32) -> [f32; 4] {
        const N: u32 = 0x8080_8080;
        const ON: u32 = 0x8080_5020;
        let (x, y) = self.origin(gu, sw, sh);
        gu.frame(x, y, W, H);
        // miss00: the arrows and the page's name.
        gu.sprite("menu    frames", 25, x + ARROWS[0], y + ARROW_Y, N);
        gu.sprite("menu    frames", 26, x + ARROWS[1], y + ARROW_Y, N);
        gu.text(&self.tabs()[self.tab], x + NAME_XY.0, y + NAME_XY.1, 0, [0x80; 4]);
        if self.row == 0 {
            gu.cursor(x + NAME_XY.0 - 4.0, y + NAME_XY.1);
        }
        if self.on_mods() {
            self.mods_draw(gu, x, y);
            return [x, y, W, H];
        }
        let ctls = self.controls();
        let focus = |row: usize, col: usize| self.row == row && self.col == col;
        let mut hand = None;
        let rows = self.rows();
        let top = self.view_top();
        self.drawn.set(Some(top));
        // A long page's headings stop short of the scroll bar.
        let head_room = if rows.len() > ROWS { W - 52.0 } else { f32::INFINITY };
        for (i, r) in rows.iter().enumerate().skip(top).take(ROWS) {
            let hy = y + Self::TOP + PITCH * (i - top) as f32;
            // The bullet (465 cell 2, drawn at its place (20, 27) on the page) moved to the heading.
            if let Some(b) = gu.cell_bounds("menu    windowps", 465, 2) {
                gu.sprite_cells("menu    windowps", 465, 2..3, x + 20.0 - b[0], hy + 2.0 - b[1], N);
            }
            let mut head = r.label.clone();
            let icon_w = if self.warns(r) { 16.0 } else { 0.0 };
            while gu.label_width(&head) > head_room - icon_w && head.pop().is_some() {}
            gu.label(&head, x + 32.0, hy, N, false);
            let icon =
                if self.warns(r) { gu.warning_icon(x + 32.0 + gu.label_width(&head) + 4.0, hy) + 4.0 } else { 0.0 };
            // A slider's value at the heading's end, right-aligned to the slider's (cut to the room left).
            if matches!(Self::ctl(r), Ctl::Slider) {
                let room = SLIDER_X + SLIDER_W - 32.0 - gu.label_width(&r.label) - icon - 16.0;
                let mut v = self.shown(r);
                while gu.label_width(&v) > room && v.pop().is_some() {}
                let vw = gu.label_width(&v);
                gu.label(&v, x + SLIDER_X + SLIDER_W - vw, hy, N, false);
            }
            for (_, c, b) in ctls.iter().filter(|c| c.0 == i + 1) {
                let on = focus(i + 1, *c) && !self.edit;
                match Self::ctl(r) {
                    Ctl::Buttons(_) => {
                        let d = if on { -1.0 } else { 0.0 };
                        button(gu, [x + b[0] + d, y + b[1] + d, b[2], b[3]], if on { ON } else { N });
                        // A caption cut to its button (a row narrowed to fit the frame).
                        let mut cap = r.choices[*c].1.clone();
                        while gu.label_width(&cap) > b[2] - 12.0 && cap.pop().is_some() {}
                        gu.label(&cap, x + b[0] + 5.0 + d, y + b[1] + 1.0 + d, if on { ON } else { N }, true);
                        if r.choices[*c].0 == self.get(r.val) {
                            marker(gu, x + b[0], y + b[1], b[2]);
                        }
                    }
                    Ctl::Slider => {
                        // The Config pages' slider: track windowps 383, fill 384 (brighter while edited).
                        let (n, k) = self.stops(r);
                        let f = if n > 1 { k as f32 / (n - 1) as f32 } else { 1.0 };
                        let editing = self.edit && focus(i + 1, 0);
                        // The track is baked into each page's backing (465 cells 8..10 under conf2win child 3 at (88, 80)).
                        gu.sprite_cells("menu    windowps", 465, 8..11, x + b[0] - 88.0, y + b[1] - 80.0, N);
                        if f > 0.0 {
                            gu.sprite_scaled(
                                "menu    windowps",
                                384,
                                x + b[0],
                                y + b[1],
                                f,
                                1.0,
                                if editing { 0xa0a0_a0a0 } else { N },
                            );
                        }
                    }
                }
                if focus(i + 1, *c) && !self.edit {
                    hand = Some((x + b[0], y + b[1]));
                }
            }
        }
        if let Some((hx, hy)) = hand {
            gu.cursor(hx, hy);
        }
        // A page longer than ROWS: the Config pages' bar at the right edge. In game the site is there on every page,
        // so the wheel stays with the screen (not the camera behind it); the title screen has no bar input.
        let (bx, by, bh) = (x + W - 12.0, y + Self::TOP, PITCH * ROWS as f32);
        if rows.len() > ROWS {
            gu.scroll_bar(bx, by, bh, rows.len(), ROWS, top);
        }
        if self.in_game {
            gu.bar_site(super::scrollbar::Owner::Settings, bx, by, bh, rows.len(), ROWS, top);
        }
        [x, y, W, H]
    }

    /// The first row shown, moved as little as it takes for the cursor's row to show (the page name keeps it).
    fn view_top(&self) -> usize {
        let n = self.rows().len();
        let mut top = self.top.get().min(n.saturating_sub(ROWS));
        if let Some(i) = self.row.checked_sub(1) {
            super::scrollbar::keep_in_view(&mut top, i.min(n.saturating_sub(1)), ROWS);
        }
        self.top.set(top);
        top
    }

    /// The DAT Packs / Mods list's first row: the shared top, inside this page's list and keeping the cursor in view.
    fn mods_top(&self) -> usize {
        let n = self.mods_total();
        let mut top = self.mods_ui.as_ref().map_or(0, |m| m.top).min(n.saturating_sub(super::modsui::VISIBLE));
        if let Some(i) = self.row.checked_sub(1) {
            super::scrollbar::keep_in_view(&mut top, i.min(n.saturating_sub(1)), super::modsui::VISIBLE);
        }
        top
    }

    /// The bar's message (a row, a page, the thumb's place) on a long page: the rows scroll and the hand stays on its
    /// screen line (scrollbar::rows_abs, the row lists' rule), moving to the row now there. True when the page moved.
    pub fn bar(&mut self, m: super::scrollbar::Msg) -> bool {
        if self.on_mods() {
            return self.mods_bar(m);
        }
        if self.edit {
            return false;
        }
        let n = self.rows().len();
        let mut top = self.view_top();
        let mut at = self.row.checked_sub(1).unwrap_or(top);
        let moved = super::scrollbar::rows_abs(m, &mut top, &mut at, n, ROWS);
        self.top.set(top);
        if moved && self.row != 0 {
            self.row = at + 1;
            self.col = self.marked_col().min(self.cols(self.row).saturating_sub(1));
        }
        moved
    }

    /// Puts the cursor on a page and row (offscreen shots; 0 the page name).
    pub fn goto(&mut self, tab: usize, row: usize) {
        self.tab = tab.min(self.tabs().len() - 1);
        if self.on_mods() {
            let keys = self.catalogue_keys.clone();
            let m = self.mods_ui.get_or_insert_with(|| super::modsui::Mods::open(keys));
            m.wait_scan();
            let _ = m.tick(&mut self.s.mods);
        }
        self.row = row.min(self.row_count());
        self.col = self.marked_col();
        self.top.set(0);
        self.drawn.set(None);
        if let Some(m) = self.mods_ui.as_mut().filter(|_| self.kind == Kind::Settings && self.tab >= PACKS) {
            m.top = 0;
            m.follow(self.row);
        }
    }

    /// Extras turned to a Lua mod's page (`/lua settings`).
    pub fn goto_mod(&mut self, id: &str) {
        if let Some(k) = self.mod_pages.iter().position(|p| p.id == id) {
            self.goto(EXTRA_TABS.len() + k, 1);
        }
    }

    /// Ours, not retail: the Background row carries a warning while real character shadows are on (their full-screen
    /// receive pass runs at the Background size, so a larger one costs more).
    fn warns(&self, r: &Row) -> bool {
        matches!(r.val, Val::Size(_, _, Sizes::Background)) && self.s.actor_shadows != 0
    }

    /// The help bar's text for the cursor's row, with when a change shows.
    pub fn help(&self) -> String {
        if self.on_mods() {
            return if self.s.modern_ui { self.modern_mods_help() } else { self.mods_help() };
        }
        let Some(r) = self.row.checked_sub(1).and_then(|i| self.rows().get(i).cloned()) else {
            return format!("Left / Right: another page of {}.", self.title().to_lowercase());
        };
        self.row_help(&r)
    }

    fn row_help(&self, r: &Row) -> String {
        let when = match r.when {
            When::Now => "",
            When::NextZone => " Takes effect at the next zone load.",
            When::Restart => " Takes effect on restart.",
        };
        let warn = if self.warns(r) { format!("{WARNING} ") } else { String::new() };
        let why = match r.val {
            Val::MaterialMaps if !crate::material::gpu_supported() => {
                " Unavailable here: the GPU (or the OpenGL backend) has no BC texture compression.".to_string()
            }
            Val::Upscaler => match (crate::render::upscale::status(1), crate::render::upscale::status(2)) {
                (Err(e), _) => format!(" Unavailable here: {e}."),
                (Ok(()), Err(e)) => format!(" {e}."),
                _ => String::new(),
            },
            _ => String::new(),
        };
        format!("{warn}{}{when}{why}", r.help)
    }

    pub fn title(&self) -> &'static str {
        if self.kind == Kind::Extras { "Extras" } else { "Settings" }
    }
}

/// The Settings window's pages (client/modern/config.rs): any row of ours, Settings' or Extras', by its label, whatever
/// page this state is on. A row left out here (in game, or with the modern interface) is None.
impl SettingsUi {
    fn find(&self, label: &str) -> Option<Row> {
        if label == NAMEPLATES.label {
            return self.s.modern_ui.then(|| Row::from(&NAMEPLATES));
        }
        let pages = (0..PACKS).map(|t| (Kind::Settings, t)).chain((0..EXTRA_TABS.len()).map(|t| (Kind::Extras, t)));
        let ours = pages
            .flat_map(|(k, t)| rows(k, t, self.in_game, self.s.modern_ui).iter())
            .find(|r| r.label == label)
            .map(Row::from)
            .map(|mut r| {
                if matches!(r.val, Val::Neural) {
                    neural_row(&mut r, self.s.modern_ui);
                }
                r
            });
        // Else a bundled mod's, in its extra's place.
        ours.or_else(|| self.tab_rows.iter().position(|(_, r)| r.label == label).map(|i| self.tab_row(i)))
    }

    fn vrow(&self, r: &Row) -> VRow {
        let ctl = match Self::ctl(r) {
            Ctl::Buttons(_) if actions(r) => VCtl::Actions(r.choices.iter().map(|c| c.1.clone()).collect()),
            Ctl::Buttons(_) => {
                VCtl::Buttons(r.choices.iter().map(|c| (c.1.to_string(), c.0 == self.get(r.val))).collect())
            }
            Ctl::Slider => {
                let (n, at) = self.stops(r);
                VCtl::Slider { n, at, shown: self.shown(r) }
            }
        };
        let label = if self.warns(r) { format!("{} \u{26a0}", r.label) } else { r.label.to_string() };
        VRow { label, ctl }
    }

    /// Whether the row named `label` holds a retail setting (a config-tool value, a size, Gamma Base, Party TP).
    pub fn retail(&self, label: &str) -> bool {
        self.find(label).is_some_and(|r| matches!(r.val, Val::Tool(_) | Val::Size(..) | Val::Gamma | Val::PartyTp))
    }

    /// The row named `label` as the modern layer draws it, and its help line.
    pub fn item(&self, label: &str) -> Option<(VRow, String)> {
        let r = self.find(label)?;
        Some((self.vrow(&r), plain(&self.row_help(&r))))
    }

    /// The row named `label` set: its button `x` taken, or its slider to stop `x`.
    pub fn item_set(&mut self, label: &str, x: usize, click: bool) {
        let Some(r) = self.find(label) else { return };
        self.sounds.clear();
        match Self::ctl(&r) {
            Ctl::Buttons(_) => {
                let before = self.s.clone();
                if let Some(c) = r.choices.get(x) {
                    self.set(r.val, c.0);
                }
                self.dirty |= self.s != before;
                self.sounds.push(Se::Select);
            }
            Ctl::Slider => {
                if self.stops(&r).1 != x {
                    self.set_stop(&r, x);
                    if !click {
                        self.sounds.push(Se::Cursor);
                    }
                }
                self.ui_mouse |= click && matches!(r.val, Val::ResetPlaces);
            }
        }
    }

    /// UI Setup's pick done: Reset or From goes to the app, and the row reads As Moved again.
    fn ui_done(&mut self) {
        let pick = std::mem::take(&mut self.ui_pick);
        self.ui_mouse = false;
        self.s.reset_places = pick == 1;
        self.s.copy_ui = pick.checked_sub(2).filter(|k| *k < self.profiles.len());
        self.dirty |= self.s.reset_places || self.s.copy_ui.is_some();
    }

    /// Enter in the modern pages on UI Setup (the topic page's row `label`, else this page's cursor row): its pick
    /// done; true when there was one.
    pub fn ui_enter(&mut self, label: Option<&str>) -> bool {
        let row = match label {
            Some(l) => self.find(l),
            None => self.row.checked_sub(1).and_then(|i| self.rows().get(i).cloned()),
        };
        if self.ui_pick == 0 || !row.is_some_and(|r| matches!(r.val, Val::ResetPlaces)) {
            return false;
        }
        self.ui_done();
        self.sounds.push(Se::Select);
        true
    }

    /// Each frame the mouse's buttons are up: a UI Setup pick the mouse made (a click, a drag let go) is done.
    pub fn mouse_up(&mut self) {
        if self.ui_mouse {
            self.ui_done();
        }
    }

    /// Every label of ours, for the Settings window's test that each row has a place.
    #[cfg(test)]
    pub fn all_labels(in_game: bool, modern: bool) -> Vec<&'static str> {
        let pages = (0..PACKS).map(|t| (Kind::Settings, t)).chain((0..EXTRA_TABS.len()).map(|t| (Kind::Extras, t)));
        pages
            .flat_map(|(k, t)| rows(k, t, in_game, modern).iter())
            .map(|r| r.label)
            .chain(modern.then_some(NAMEPLATES.label))
            .collect()
    }
}

/// A row as the modern layer draws it: its heading and controls (its help is the page's line while it has the cursor).
pub struct VRow {
    pub label: String,
    pub ctl: VCtl,
}

/// Buttons (caption, the choice that holds), or a slider (stops, the one it is at, the value shown).
pub enum VCtl {
    Buttons(Vec<(String, bool)>),
    Slider {
        n: usize,
        at: usize,
        shown: String,
    },
    /// Buttons that do something when pressed (Neural Rendering's setup), not a choice: the cursor moves along them
    /// and Enter or a click presses one.
    Actions(Vec<String>),
}

/// The page as the modern layer draws it; the cursor's row (0 the page name) and column.
pub struct View {
    pub tabs: Vec<String>,
    pub tab: usize,
    pub rows: Vec<VRow>,
    pub row: usize,
    pub col: usize,
    pub help: String,
}

/// A help line for the modern page: without the Config tool's value numbers ("0034: ") and our "(not retail)" notes.
fn plain(help: &str) -> String {
    // The Background row's warning goes first; the numbers come off the help behind it.
    if let Some(rest) = help.strip_prefix(WARNING).map(str::trim_start) {
        return format!("{WARNING} {}", plain(rest));
    }
    let body = match help.split_once(": ") {
        Some((head, rest))
            if head.starts_with(|c: char| c.is_ascii_digit())
                && head.chars().all(|c| c.is_ascii_digit() || c == ' ' || c == '/') =>
        {
            rest
        }
        _ => help,
    };
    let body = body.replace(" (not retail)", "");
    let mut c = body.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

impl SettingsUi {
    pub fn view(&self) -> View {
        let rows = if self.on_mods() {
            let offers = self.offers(self.lua_page(), false);
            let lua = self.lua_page();
            let installed = self.on_page().into_iter().enumerate().map(|(i, k)| {
                let (m, on) = (&self.s.mods[k], self.mod_on(k));
                let mut b = vec![("ON".into(), on), ("OFF".into(), !on)];
                if !lua {
                    b.push(("Move".into(), false));
                }
                VRow { label: format!("{}. {}", i + 1, m.name), ctl: VCtl::Buttons(b) }
            });
            installed
                .chain(
                    offers
                        .into_iter()
                        .map(|o| VRow { label: o.label, ctl: VCtl::Buttons(vec![(o.button.into(), false)]) }),
                )
                .collect()
        } else {
            self.rows().iter().map(|r| self.vrow(r)).collect()
        };
        View { tabs: self.tabs(), tab: self.tab, rows, row: self.row, col: self.col, help: plain(&self.help()) }
    }

    /// The modern layer's mouse: page `t`.
    pub fn m_tab(&mut self, t: usize) {
        if t != self.tab {
            self.edit = false;
            self.turn(t as i32 - self.tab as i32);
        }
    }

    /// The cursor to a control (row from 1); true when it moved.
    pub fn m_point(&mut self, row: usize, col: usize) -> bool {
        if self.edit || self.mods_ui.as_ref().is_some_and(|m| m.held.is_some()) || (row, col) == (self.row, self.col) {
            return false;
        }
        (self.row, self.col) = (row, col);
        let (mods, row) = (self.on_mods(), self.row);
        if let Some(m) = self.mods_ui.as_mut().filter(|_| mods) {
            m.follow(row);
        }
        true
    }

    /// A click on a button: the cursor there and Enter.
    pub fn m_click(&mut self, row: usize, col: usize) {
        self.sounds.clear();
        self.m_point(row, col);
        if self.on_mods() {
            self.mods_enter();
        } else {
            self.enter();
        }
    }

    /// A slider set to stop `i` by the pointer.
    /// A slider row set to stop `i`, by the mouse (`mouse`) or the keys.
    pub fn m_slide(&mut self, row: usize, i: usize, mouse: bool) {
        self.sounds.clear();
        let Some(r) = row.checked_sub(1).and_then(|k| self.rows().get(k).cloned()) else { return };
        (self.row, self.col, self.edit) = (row, 0, false);
        let (_, at) = self.stops(&r);
        if at != i {
            self.set_stop(&r, i);
            self.sounds.push(Se::Cursor);
        }
        self.ui_mouse |= mouse && matches!(r.val, Val::ResetPlaces);
    }
}

/// The DAT Packs and Mods pages (client/modsui.rs): the installed DAT packs (ON / OFF / Move) or Lua mods (ON / OFF),
/// then the offers of that kind (Install / Update).
impl SettingsUi {
    fn on_mods(&self) -> bool {
        self.kind == Kind::Settings && (self.tab == PACKS || self.tab == MODS)
    }

    /// The Mods page (Lua mods), not DAT Packs.
    pub fn lua_page(&self) -> bool {
        self.tab == MODS
    }

    /// The indexes in `s.mods` of the page's kind, in order.
    fn on_page(&self) -> Vec<usize> {
        let lua = self.lua_page();
        (0..self.s.mods.len()).filter(|&i| self.lua_names.contains(&self.s.mods[i].name) == lua).collect()
    }

    /// Rows below the page name.
    fn row_count(&self) -> usize {
        if self.on_mods() { self.mods_total() } else { self.rows().len() }
    }

    pub fn offers(&self, lua: bool, server: bool) -> Vec<super::modsui::Offer> {
        self.mods_ui.as_ref().map(|m| m.offers(lua, server)).unwrap_or_default()
    }

    fn mods_total(&self) -> usize {
        self.on_page().len() + self.offers(self.lua_page(), false).len()
    }

    /// Buttons on a row: ON / OFF (and Move for a pack, Update for a mod with one), or an offer's one.
    fn mods_cols(&self, row: usize) -> usize {
        match row.checked_sub(1) {
            Some(i) if i < self.on_page().len() => {
                if self.lua_page() {
                    2 + self.mod_update(i).is_some() as usize
                } else {
                    3
                }
            }
            _ => 1,
        }
    }

    /// The newer version the catalogue has of the page's mod `i` (Lua mods only: a DAT pack's update is an offer).
    pub fn mod_update(&self, i: usize) -> Option<String> {
        let id = self.mod_id(i).filter(|_| self.lua_page())?;
        self.mods_ui.as_ref()?.update_for(&id).map(str::to_string)
    }

    /// The page's mod `i` updated from the catalogue (after the install running, if one is).
    pub fn mod_update_now(&mut self, i: usize) {
        let ok = match self.mod_id(i) {
            Some(id) => self.mods_ui.as_mut().is_some_and(|m| m.update(&id)),
            None => false,
        };
        self.sounds.push(if ok { Se::Select } else { Se::Error });
    }

    fn mods_marked(&self) -> usize {
        let sh = self.on_page();
        match self.row.checked_sub(1).and_then(|i| sh.get(i)).copied() {
            Some(k) if !self.mod_on(k) => 1,
            _ => 0,
        }
    }

    /// Whether mod `k` is on as its page shows it: a Lua mod kept per character or job by this one's switch.
    fn mod_on(&self, k: usize) -> bool {
        let m = &self.s.mods[k];
        if !self.lua_page() {
            return m.enabled;
        }
        let (c, j) = self.scope_at.as_ref().map_or((None, None), |(c, j)| (Some(c.as_str()), j.as_deref()));
        m.active(c, j).unwrap_or(m.enabled)
    }

    /// Mod `k` switched on or off as its page shows it: a Lua mod kept per character or job switches this one's,
    /// and starts or stops at once (in game). False when there is nothing to switch yet (ModRef::switch).
    fn set_mod(&mut self, k: usize, on: bool) -> bool {
        let was = self.mod_on(k);
        let (c, j) = self.scope_at.as_ref().map_or((None, None), |(c, j)| (Some(c.as_str()), j.as_deref()));
        let lua = self.lua_page();
        let m = &mut self.s.mods[k];
        if !lua {
            m.enabled = on;
        } else if !m.switch(c, j, on) {
            return false;
        } else {
            self.mod_changes.push((m.name.clone(), super::lua::ENABLED.into(), on.into()));
        }
        self.dirty |= was != on;
        true
    }

    /// Per frame: the archive scan, the catalogue and an install coming in.
    pub fn tick(&mut self) {
        if let Some(m) = self.mods_ui.as_mut()
            && m.tick(&mut self.s.mods)
        {
            self.dirty = true;
            // A Lua mod just installed starts at once (in game).
            let now = crate::modpack::lua_folders();
            for id in now.iter().filter(|id| !self.lua_names.contains(*id)) {
                if self.s.mods.iter().any(|m| &m.name == id && m.enabled) {
                    self.mod_changes.push((id.clone(), super::lua::ENABLED.into(), true.into()));
                }
            }
            // A Lua mod updated while on restarts on its new files.
            let (c, j) = self.scope_at.as_ref().map_or((None, None), |(c, j)| (Some(c.as_str()), j.as_deref()));
            let updated = self.mods_ui.as_mut().map(|m| std::mem::take(&mut m.updated)).unwrap_or_default();
            for id in updated.iter().filter(|id| self.lua_names.contains(*id)) {
                if self.s.mods.iter().any(|m| &m.name == id && m.active(c, j).unwrap_or(m.enabled)) {
                    self.mod_changes.push((id.clone(), super::lua::ENABLED.into(), false.into()));
                    self.mod_changes.push((id.clone(), super::lua::ENABLED.into(), true.into()));
                }
            }
            self.lua_names = now;
            self.lua_info = crate::modpack::lua_info();
            self.installed = true;
            // A row or its Update button gone: the cursor stays on one that is there.
            if self.on_mods() {
                self.row = self.row.min(self.mods_total());
                self.col = self.col.min(self.mods_cols(self.row).saturating_sub(1));
            }
        }
    }

    fn mods_key(&mut self, key: egui::Key, page_mod: bool) -> bool {
        use egui::Key as K;
        let sh = self.on_page();
        let n = sh.len();
        if let Some(before) = self.mods_ui.as_mut().and_then(|m| m.held.take()) {
            // Moving: Up / Down carry the pack, Enter places it, Escape puts the order back.
            let i = self.row - 1;
            let mut keep = Some(before);
            match key {
                K::ArrowUp if i > 0 => {
                    self.s.mods.swap(sh[i], sh[i - 1]);
                    self.row -= 1;
                    self.sounds.push(Se::Cursor);
                }
                K::ArrowDown if i + 1 < n => {
                    self.s.mods.swap(sh[i], sh[i + 1]);
                    self.row += 1;
                    self.sounds.push(Se::Cursor);
                }
                K::Enter => {
                    self.dirty |= keep.take().is_some_and(|b| b != self.s.mods);
                    self.sounds.push(Se::Select);
                }
                K::Escape => {
                    if let Some(b) = keep.take() {
                        let name = self.s.mods[sh[i]].name.clone();
                        self.s.mods = b;
                        self.row = self
                            .on_page()
                            .iter()
                            .position(|&k| self.s.mods[k].name == name)
                            .map_or(self.row, |k| k + 1);
                    }
                    self.sounds.push(Se::Cancel);
                }
                _ => {}
            }
            if let Some(m) = self.mods_ui.as_mut() {
                m.held = keep;
                m.follow(self.row);
            }
            return false;
        }
        match key {
            K::ArrowDown | K::ArrowUp => {
                let span = self.mods_total() + 1;
                let d = if key == K::ArrowDown { 1 } else { span - 1 };
                self.row = (self.row + d) % span;
                self.col = self.mods_marked().min(self.mods_cols(self.row) - 1);
                self.sounds.push(Se::Cursor);
            }
            K::ArrowLeft | K::ArrowRight => {
                let c = self.mods_cols(self.row);
                let d = if key == K::ArrowRight { 1 } else { -1 };
                if self.row > 0 && c > 1 && !page_mod {
                    self.col = (self.col as i32 + d).rem_euclid(c as i32) as usize;
                    self.sounds.push(Se::Cursor);
                } else {
                    self.turn(d);
                }
            }
            K::Enter => self.mods_enter(),
            K::Tab => self.turn(1),
            K::Escape => return true,
            _ => {}
        }
        if let Some(m) = self.mods_ui.as_mut() {
            m.follow(self.row);
        }
        false
    }

    fn mods_enter(&mut self) {
        let Some(i) = self.row.checked_sub(1) else { return };
        let sh = self.on_page();
        let lua = self.lua_page();
        if let Some(&k) = sh.get(i) {
            if lua && self.col >= 2 {
                return self.mod_update_now(i);
            }
            if self.col < 2 && !self.set_mod(k, self.col == 0) {
                self.sounds.push(Se::Error);
                return;
            } else if self.col >= 2
                && let Some(m) = self.mods_ui.as_mut()
            {
                m.held = Some(self.s.mods.clone());
            }
            self.sounds.push(Se::Select);
        } else if self.mods_ui.as_mut().is_some_and(|m| m.install_offer(i - sh.len(), lua, false)) {
            self.sounds.push(Se::Select);
        } else {
            self.sounds.push(Se::Error);
        }
    }

    /// The shown rows' buttons, relative to the page: conf3win's three for a pack (two for a mod), conf2win's first
    /// for an offer.
    fn mods_controls(&self, top: usize) -> Vec<(usize, usize, [f32; 4])> {
        let n = self.on_page().len();
        let mut out = Vec::new();
        for (vis, i) in (top..self.mods_total()).take(super::modsui::VISIBLE).enumerate() {
            let y = Self::TOP + PITCH * vis as f32 + 14.0;
            if i < n {
                for (c, bx) in NARROW.iter().enumerate().take(self.mods_cols(i + 1)) {
                    out.push((i + 1, c, [*bx, y, 64.0, 16.0]));
                }
            } else {
                out.push((i + 1, 0, [WIDE[0], y, 88.0, 16.0]));
            }
        }
        out
    }

    /// The DAT Packs and Mods pages' bar and the wheel: the list moves and the cursor with it (not while a pack is
    /// held for a move).
    fn mods_bar(&mut self, m: super::scrollbar::Msg) -> bool {
        let n = self.mods_total();
        let mut top = self.mods_top();
        let Some(ui) = self.mods_ui.as_mut().filter(|u| u.held.is_none()) else { return false };
        let mut at = self.row.checked_sub(1).unwrap_or(top);
        let moved = super::scrollbar::rows_abs(m, &mut top, &mut at, n, super::modsui::VISIBLE);
        ui.top = top;
        if moved && self.row != 0 {
            self.row = at + 1;
            self.col = self.mods_marked().min(self.mods_cols(self.row).saturating_sub(1));
        }
        moved
    }

    fn mods_draw(&self, gu: &mut GameUi, x: f32, y: f32) {
        const N: u32 = 0x8080_8080;
        const ON: u32 = 0x8080_5020;
        let m = self.mods_ui.as_ref();
        let (top, held) = (self.mods_top(), m.is_some_and(|m| m.held.is_some()));
        self.drawn.set(Some(top));
        let sh = self.on_page();
        let n = sh.len();
        let total = self.mods_total();
        let offers = self.offers(self.lua_page(), false);
        for (vis, i) in (top..total).take(super::modsui::VISIBLE).enumerate() {
            let hy = y + Self::TOP + PITCH * vis as f32;
            if let Some(b) = gu.cell_bounds("menu    windowps", 465, 2) {
                gu.sprite_cells("menu    windowps", 465, 2..3, x + 20.0 - b[0], hy + 2.0 - b[1], N);
            }
            let (mut label, tint) = match (sh.get(i), offers.get(i.wrapping_sub(n))) {
                (Some(&k), _) => {
                    let name = &self.s.mods[k].name;
                    match m.and_then(|m| m.progress(name)) {
                        // Being updated: its per cent, lit.
                        Some(pm) => (format!("{}%  {}. {name}", pm / 10, i + 1), ON),
                        None => (format!("{}. {name}", i + 1), if held && self.row == i + 1 { ON } else { N }),
                    }
                }
                // A row being installed shows its per cent, lit.
                (None, Some(o)) => (o.label.clone(), if o.label.contains("%  ") { ON } else { N }),
                _ => continue,
            };
            while gu.label_width(&label) > W - 52.0 && label.pop().is_some() {}
            gu.label(&label, x + 32.0, hy, tint, false);
        }
        let captions: [&str; 3] = ["ON", "OFF", if self.lua_page() { "Update" } else { "Move" }];
        let mut hand = None;
        for (row, c, b) in self.mods_controls(top) {
            let on = self.row == row && self.col == c;
            let d = if on && !held { -1.0 } else { 0.0 };
            let tint = if on { ON } else { N };
            button(gu, [x + b[0] + d, y + b[1] + d, b[2], b[3]], tint);
            let cap = if row - 1 < n { captions[c] } else { offers.get(row - 1 - n).map_or("Install", |o| o.button) };
            gu.label(cap, x + b[0] + 5.0 + d, y + b[1] + 1.0 + d, tint, true);
            if row - 1 < n && c < 2 && self.mod_on(sh[row - 1]) == (c == 0) {
                marker(gu, x + b[0], y + b[1], b[2]);
            }
            if on {
                hand = Some((x + b[0], y + b[1]));
            }
        }
        if let Some((hx, hy)) = hand {
            gu.cursor(hx, hy);
        }
        let (bx, by, bh) = (x + W - 12.0, y + Self::TOP, PITCH * super::modsui::VISIBLE as f32);
        if total > super::modsui::VISIBLE {
            gu.scroll_bar(bx, by, bh, total, super::modsui::VISIBLE, top);
        }
        // As on the other pages: in game only, and on a short list too (the wheel stays with the screen).
        if self.in_game {
            gu.bar_site(super::scrollbar::Owner::Settings, bx, by, bh, total, super::modsui::VISIBLE, top);
        }
    }

    /// The DATs page (`lua` false) or the Mods page turned to.
    pub fn goto_page(&mut self, lua: bool) {
        self.goto(if lua { MODS } else { PACKS }, 0);
        self.m_mods = (0, 0);
    }

    /// The modern DAT Packs or Mods page is the one open.
    pub fn on_mods_page(&self) -> bool {
        self.on_mods()
    }

    /// The page's installed packs or mods (name, on) in order, then its offers: archives found and catalogue entries.
    /// A Lua mod goes by its mod.toml's name. `server` picks standard or server catalogue rows on DATs.
    pub fn mods_rows(&self, server: bool) -> (Vec<(String, bool)>, Vec<super::modsui::Offer>) {
        let name = |n: &String| self.lua_info.get(n).map_or_else(|| n.clone(), |i| i.name.clone());
        let packs = self.on_page().into_iter().map(|k| (name(&self.s.mods[k].name), self.mod_on(k))).collect();
        (packs, self.offers(self.lua_page(), server))
    }

    /// The page's installed pack or mod `i`'s folder (a Lua mod's id).
    pub fn mod_id(&self, i: usize) -> Option<String> {
        self.on_page().get(i).map(|&k| self.s.mods[k].name.clone())
    }

    /// The page's pack or mod `i` on or off.
    pub fn mod_enable(&mut self, i: usize, on: bool) {
        if let Some(&k) = self.on_page().get(i) {
            let done = self.set_mod(k, on);
            self.sounds.push(if done { Se::Select } else { Se::Error });
        }
    }

    /// The page's pack `i` a place up (higher priority) or down among the packs; true when it moved.
    pub fn mod_move(&mut self, i: usize, up: bool) -> bool {
        let sh = self.on_page();
        let j = if up { i.checked_sub(1) } else { Some(i + 1).filter(|&j| j < sh.len()) };
        let Some(j) = j.filter(|_| i < sh.len()) else {
            self.sounds.push(Se::Error);
            return false;
        };
        self.s.mods.swap(sh[i], sh[j]);
        self.dirty = true;
        self.sounds.push(Se::Select);
        true
    }

    /// The page's pack or mod `i` removed: its folder deleted and its entry dropped.
    pub fn mod_remove(&mut self, i: usize) {
        let Some(&k) = self.on_page().get(i) else { return };
        if self.lua_page() {
            self.mod_changes.push((self.s.mods[k].name.clone(), super::lua::ENABLED.into(), false.into()));
        }
        if super::modsui::remove_folder(&self.s.mods[k].name) {
            let m = self.s.mods.remove(k);
            self.lua_names.remove(&m.name);
            self.dirty = true;
            self.sounds.push(Se::Select);
        } else {
            self.sounds.push(Se::Error);
        }
    }

    /// The page's offer `k` (an archive found, a catalogue entry) installed.
    pub fn archive_install(&mut self, k: usize, server: bool) {
        let lua = self.lua_page();
        let ok = self.mods_ui.as_mut().is_some_and(|m| m.install_offer(k, lua, server));
        self.sounds.push(if ok { Se::Select } else { Se::Error });
    }

    pub fn mods_mut(&mut self) -> Option<&mut super::modsui::Mods> {
        self.mods_ui.as_mut()
    }

    pub fn mods_state(&self) -> Option<&super::modsui::Mods> {
        self.mods_ui.as_ref()
    }

    /// The modern page's help for its cursor (m_mods: the tabs, Install from File, the installed, the offers).
    fn modern_mods_help(&self) -> String {
        let lua = self.lua_page();
        if self.mods_ui.as_ref().is_some_and(|m| m.browse.is_some()) {
            return if lua {
                "Enter: open the folder, or install the Lua mod's folder or archive (zip, 7z, rar). Escape: back."
            } else {
                "Enter: open the folder, or install the archive (zip, 7z, rar). Escape: back."
            }
            .into();
        }
        let n = self.on_page().len();
        match self.m_mods {
            (0, _) => "Left / Right or Tab: another page of settings.".into(),
            (1, _) if lua => {
                "Pick a Lua mod's archive (zip, 7z, rar) or folder to install. It starts at the next login.".into()
            }
            (1, _) => "Pick a DAT pack archive (zip, 7z, rar) to install. Takes effect on restart.".into(),
            (st, b) if st >= 2 && st - 2 < n => match (b, lua) {
                (0, true) => "This mod on or off. Takes effect at the next login.",
                (0, false) => "This pack on or off. Takes effect on restart.",
                (1 | 2, _) => "A higher pack's textures win over a lower one's. Takes effect on restart.",
                (_, true) => "Deletes this mod's folder. Its settings and saved data are kept.",
                _ => "Deletes this pack's folder.",
            }
            .into(),
            (st, _) => self
                .offers(self.lua_page(), false)
                .into_iter()
                .nth(st.saturating_sub(2 + n))
                .map_or_else(String::new, |o| o.help),
        }
    }

    fn mods_help(&self) -> String {
        let n = self.on_page().len();
        let m = self.mods_ui.as_ref();
        match self.row.checked_sub(1) {
            None => "Left / Right: another page of settings.".into(),
            Some(_) if m.is_some_and(|m| m.held.is_some()) => {
                "Up / Down: move the pack. Enter: place it here. Escape: put it back.".into()
            }
            Some(_) if m.and_then(|m| m.error.as_ref()).is_some() => {
                format!("The last install failed: {}", m.and_then(|m| m.error.clone()).unwrap_or_default())
            }
            Some(i) if i < n && self.lua_page() => match self.mod_update(i) {
                Some(v) if self.col >= 2 => {
                    format!("Update downloads version {v} from GitHub. A mod that is on restarts on it.")
                }
                Some(v) => format!("A Lua mod: ON / OFF. Version {v} is out: Update gets it."),
                None => "A Lua mod: ON / OFF. Takes effect at the next login.".into(),
            },
            Some(i) if i < n => format!(
                "DAT pack {} of {n}: a higher one's textures win. ON / OFF, or Move it. Takes effect on restart.",
                i + 1
            ),
            Some(i) => self.offers(self.lua_page(), false).into_iter().nth(i - n).map_or_else(String::new, |o| o.help),
        }
    }
}

/// A blank Config page button: conf2win's 88-px "ON" (windowps 105) or conf3win's 64-px "Log" (379) without its
/// caption, over the dark copy at (+2, +2) that the windows' sprites bake in under each button (comwin 12 and
/// windowps 465: buttonto cells coloured (1, 1, 1, 169), alpha blended) and the additive body needs; other widths
/// stretch 105's two buttonto cells.
pub(super) fn button(gu: &mut GameUi, r: [f32; 4], tint: u32) {
    let k = match r[2] as u32 {
        88 => Some(105),
        64 => Some(379),
        _ => None,
    };
    if let Some(k) = k {
        // Tint 1 / 128 takes the cells' colour to about 0; blend word 0x44 = PS2 (Cs - Cd) * As + Cd.
        gu.sprite_base("menu    windowps", k, r[0] + 2.0, r[1] + 2.0, 0x8001_0101, 0x44);
        gu.sprite_base("menu    windowps", k, r[0], r[1], tint, 0);
        return;
    }
    // Other widths: 105's two buttonto cells stretched (the left one to all but the right end's 40 px), base first.
    let left = (r[2] - 40.0).max(8.0);
    for (dx, t, blend) in [(2.0, 0x8001_0101, 0x44), (0.0, tint, 0)] {
        gu.cell_stretch_blend("menu    windowps", 105, 0, r[0] + dx, r[1] + dx, left, r[3], t, blend);
        gu.cell_stretch_blend("menu    windowps", 105, 1, r[0] + dx + left, r[1] + dx, r[2] - left, r[3], t, blend);
    }
}

/// The chosen button's red underline: windowps 387 at (x + 37, y + 4) for an 88-px button, 412 for a 64-px one
/// (FUN_1018f4a0 / FUN_1018f510); other widths stretch 387's middle.
pub(super) fn marker(gu: &mut GameUi, x: f32, y: f32, w: f32) {
    match w as u32 {
        88 => {
            gu.sprite("menu    windowps", 387, x + 37.0, y + 4.0, 0x8080_8080);
        }
        64 => {
            gu.sprite("menu    windowps", 412, x + 37.0, y + 4.0, 0x8080_8080);
        }
        _ => {
            gu.cell_stretch("menu    windowps", 387, 0, x + 6.0, y + 17.0, 9.0, 3.0, 0x8080_8080);
            gu.cell_stretch("menu    windowps", 387, 2, x + 15.0, y + 17.0, w - 30.0, 3.0, 0x8080_8080);
            gu.cell_stretch("menu    windowps", 387, 1, x + w - 15.0, y + 17.0, 8.0, 3.0, 0x8080_8080);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nameplates_are_a_modern_setting() {
        let mut ui = SettingsUi::open(&Config::default(), [1280, 800]);
        ui.s.modern_ui = false;
        assert!(ui.item("Nameplates").is_none());
        ui.s.modern_ui = true;
        let (row, _) = ui.item("Nameplates").unwrap();
        assert!(matches!(row.ctl, VCtl::Slider { n: 4, at: 0, shown } if shown == "Off"));
        ui.item_set("Nameplates", 2, true);
        assert_eq!(ui.s.nameplates, super::super::nameplates::Mode::Fightable);
        let (row, _) = ui.item("Nameplates").unwrap();
        assert!(matches!(row.ctl, VCtl::Slider { at: 2, shown, .. } if shown == "Fightable NPCs"));
    }

    /// Neural Rendering's row by its state: the buttons, and the help (the engine's sentences, the DLL's three points,
    /// no download link).
    #[test]
    fn neural_rows() {
        use crate::client::neural::{Found, State, set_for_test};
        let mut ui = SettingsUi::open(&Config::default(), [1280, 800]);
        ui.s.modern_ui = false;
        set_for_test(State::Downloading(3_100_000, 12_000_000), vec![]);
        assert_eq!(ui.find("Neural Rendering").unwrap().choices[0].1, "3.1 / 12.0 MB");
        ui.s.modern_ui = true;
        let row = |state: State, found: Vec<Found>| {
            set_for_test(state, found);
            ui.find("Neural Rendering").map(|r| (r.choices.iter().map(|c| c.1.clone()).collect::<Vec<_>>(), r.help))
        };
        let (c, h) = row(State::Absent, vec![]).unwrap();
        assert_eq!(c, ["ON", "OFF"]);
        assert!(h.contains("downloads the engine (12 MB)"), "{h}");
        let (c, _) = row(State::Downloading(3_100_000, 12_000_000), vec![]).unwrap();
        assert_eq!(c, ["Downloading 3.1 of 12.0 MB"]);
        let game =
            Found { path: "/g/nvngx_dlssnr.dll".into(), game: "Example Game".into(), note: "Usable: 310.9.16".into() };
        let (c, h) = row(State::NeedsDll, vec![game.clone()]).unwrap();
        assert_eq!(c[0], "Use the One in Example Game");
        assert!(c.iter().any(|c| c == "Open Folder"));
        assert!(h.contains("can't distribute") && h.contains("never run"), "{h}");
        assert!(h.contains("Usable: 310.9.16."), "{h}");
        assert!(!h.contains("http") && !h.contains(" own "), "{h}");
        let (c, _) = row(State::Making(0.4), vec![]).unwrap();
        assert_eq!(c, ["Making the Model: 40%"]);
        let (c, h) = row(State::Ready("Ready: the small and original models".into()), vec![]).unwrap();
        assert_eq!(c, ["ON", "OFF"]);
        assert!(h.ends_with("Ready: the small and original models."), "{h}");
        let v = ui.vrow(&ui.find("Neural Rendering").unwrap());
        assert!(matches!(v.ctl, VCtl::Buttons(_)));
        set_for_test(State::NeedsDll, vec![]);
        assert!(matches!(ui.vrow(&ui.find("Neural Rendering").unwrap()).ctl, VCtl::Actions(_)));
        // The classic page: short captions, the game in the help.
        ui.s.modern_ui = false;
        set_for_test(State::NeedsDll, vec![game]);
        let r = ui.find("Neural Rendering").unwrap();
        assert_eq!(r.choices.iter().map(|c| c.1.as_str()).collect::<Vec<_>>(), ["Use It", "Open Folder"]);
        assert!(r.help.contains("the one in Example Game"), "{}", r.help);
        set_for_test(State::Absent, vec![]);
    }

    /// A page's frame holds 7 rows; at the title the Client page leaves out UI Setup and nothing else.
    #[test]
    fn pages_fit_their_frame() {
        for kind in [Kind::Settings, Kind::Extras] {
            for tab in 0..TABS.len() {
                for (in_game, modern) in [(false, false), (true, false), (false, true), (true, true)] {
                    assert!(rows(kind, tab, in_game, modern).len() <= 7, "{kind:?} page {tab}");
                }
            }
        }
        let (title, game) = (rows(Kind::Settings, 6, false, false), rows(Kind::Settings, 6, true, false));
        assert_eq!(title.len() + 1, game.len());
        assert!(
            !title.iter().any(|r| matches!(r.val, Val::ResetPlaces))
                && matches!(game.last().unwrap().val, Val::ResetPlaces)
        );
    }

    /// UI Setup's slider only picks: stepping onto Reset or From does nothing until Enter (Escape drops the pick),
    /// and a mouse pick is done when the button is let go.
    #[test]
    fn ui_setup_picks_then_does() {
        let mut ui = SettingsUi::open(&Config::default(), [1280, 800]);
        ui.in_game = true;
        ui.profiles = vec![("Asura-Tsetse".into(), "WHM".into()), ("Asura-Tsetse".into(), "WAR".into())];
        let row = rows(Kind::Settings, 6, true, false).len();
        ui.goto(6, row);
        ui.key(egui::Key::Enter);
        ui.key(egui::Key::ArrowRight);
        ui.key(egui::Key::ArrowRight);
        assert!(!ui.dirty && !ui.s.reset_places && ui.s.copy_ui.is_none());
        let r = ui.rows()[row - 1].clone();
        assert_eq!(ui.shown(&r), "From Tsetse WHM?");
        ui.key(egui::Key::Escape);
        assert!(!ui.dirty && ui.s.copy_ui.is_none());
        assert_eq!(ui.shown(&r), "As Moved");
        ui.key(egui::Key::Enter);
        ui.key(egui::Key::ArrowRight);
        ui.key(egui::Key::Enter);
        assert!(ui.dirty && ui.s.reset_places && ui.s.copy_ui.is_none());
        assert_eq!(ui.shown(&r), "As Moved");
        // The modern pages: a drag across the stops picks; letting go does the last one.
        (ui.dirty, ui.s.reset_places) = (false, false);
        ui.m_slide(row, 1, true);
        ui.m_slide(row, 3, true);
        assert!(!ui.dirty && !ui.s.reset_places);
        ui.mouse_up();
        assert!(ui.dirty && !ui.s.reset_places && ui.s.copy_ui == Some(1));
        // Their keys: Enter on the row does the pick.
        (ui.dirty, ui.s.copy_ui) = (false, None);
        ui.m_slide(row, 2, false);
        ui.mouse_up();
        assert!(!ui.dirty);
        assert!(ui.ui_enter(None) && ui.dirty && ui.s.copy_ui == Some(0));
    }

    /// A bundled mod's rows on our Extras tabs stand at their places; its other rows make its page; a choice there
    /// goes to the app as the mod's change.
    #[test]
    fn mod_rows_on_our_tabs() {
        let mut ui = SettingsUi::open_kind(&Config::default(), [1280, 800], Kind::Extras);
        let row = |key: &str, tab: &str, place| ModRow {
            preview: None,
            key: key.into(),
            label: key.into(),
            help: String::new(),
            choices: vec![("OFF".into(), 0.into()), ("3 s".into(), 3.into())],
            at: 0,
            tab: tab.into(),
            place,
            place_modern: None,
            edit: Edit::Choice,
        };
        ui.set_mod_pages(vec![ModPage {
            id: "m".into(),
            name: "M".into(),
            rows: vec![row("first", "Misc.", Some(0)), row("own", "", None), row("last", "Misc.", None)],
        }]);
        assert_eq!((ui.mod_pages.len(), ui.mod_pages[0].rows.len()), (1, 1));
        ui.tab = 3;
        let shown = ui.rows();
        assert_eq!((shown.first().unwrap().label.as_str(), shown.last().unwrap().label.as_str()), ("first", "last"));
        assert_eq!(shown.len(), rows(Kind::Extras, 3, false, false).len() + 2);
        ui.set(shown[0].val, 1);
        assert_eq!(ui.mod_changes, [("m".to_string(), "first".to_string(), serde_json::Value::from(3))]);
        assert_eq!(ui.get(shown[0].val), 1);
    }

    /// A mod page longer than ROWS: the rows shown follow the cursor, only they have controls (at the shown lines),
    /// and the bar's messages scroll it with the hand on its line.
    #[test]
    fn long_pages_scroll() {
        use super::super::scrollbar::Msg;
        let mut ui = SettingsUi::open_kind(&Config::default(), [1280, 800], Kind::Extras);
        let row = |k: usize| ModRow {
            preview: None,
            key: format!("k{k}"),
            label: format!("Row {k}"),
            help: String::new(),
            choices: vec![("ON".into(), true.into()), ("OFF".into(), false.into())],
            at: 0,
            tab: String::new(),
            place: None,
            place_modern: None,
            edit: Edit::Choice,
        };
        let page = |id: &str| ModPage { id: id.into(), name: id.to_uppercase(), rows: (0..20).map(row).collect() };
        ui.set_mod_pages(vec![page("l"), page("m")]);
        ui.tab = ui.tabs().len() - 1;
        assert_eq!(ui.rows().len(), 20);
        let shown = |ui: &SettingsUi| {
            let c = ui.controls();
            (c.iter().map(|c| c.0).min().unwrap(), c.iter().map(|c| c.0).max().unwrap())
        };
        // At the top: rows 1..=7, the last at the frame's last line.
        ui.row = 1;
        assert_eq!((ui.view_top(), shown(&ui)), (0, (1, ROWS)));
        assert!(ui.controls().iter().all(|c| c.2[1] + c.2[3] <= H));
        // Down past the last line scrolls one row.
        for _ in 0..ROWS {
            ui.key(egui::Key::ArrowDown);
        }
        assert_eq!((ui.row, ui.view_top(), shown(&ui)), (ROWS + 1, 1, (2, ROWS + 1)));
        // Up from the page name wraps to the last row, the page's end in view.
        ui.row = 0;
        ui.key(egui::Key::ArrowUp);
        assert_eq!((ui.row, ui.view_top()), (20, 20 - ROWS));
        // The bar: a page up moves the rows and the hand stays on its line; the thumb's place sets the top.
        ui.row = 20;
        assert!(ui.bar(Msg::PageUp));
        assert_eq!(ui.view_top(), 20 - 2 * ROWS);
        assert_eq!(ui.row - ui.view_top(), ROWS);
        assert!(ui.bar(Msg::Set(0)));
        assert_eq!(ui.view_top(), 0);
        assert!(!ui.bar(Msg::Up));
        // Turning from a deep row to another long page starts it at its top, the hand on the last line shown.
        ui.tab = ui.tabs().len() - 2;
        ui.row = 20;
        assert_eq!(ui.view_top(), 20 - ROWS);
        ui.key(egui::Key::Tab);
        assert_eq!((ui.tab, ui.row, ui.view_top()), (ui.tabs().len() - 1, ROWS, 0));
        // The pages shifting under the screen leave the cursor on a row that is there, and the page drawn.
        ui.row = 20;
        let short = ModPage { id: "s".into(), name: "S".into(), rows: (0..12).map(row).collect() };
        ui.set_mod_pages(vec![page("l"), short]);
        assert_eq!((ui.row, ui.view_top()), (12, 12 - ROWS));
        assert!(!ui.controls().is_empty());
        assert!(ui.bar(Msg::Up));
    }

    /// Shift+Tab (LB) while a slider is edited lets go of it: no key then reads a row from the page name.
    #[test]
    fn turning_ends_an_edit() {
        let mut ui = SettingsUi::open(&Config::default(), [1280, 800]);
        let slider = (1..=ui.rows().len())
            .find(|&r| matches!(SettingsUi::ctl(&ui.rows()[r - 1]), Ctl::Slider))
            .expect("a slider on the first page");
        ui.row = slider;
        ui.key(egui::Key::Enter);
        assert!(ui.edit);
        ui.tab_back();
        assert!(!ui.edit);
        // A stuck edit on the page name is let go, not read.
        (ui.edit, ui.row) = (true, 0);
        ui.key(egui::Key::ArrowRight);
        assert!(!ui.edit);
    }

    /// A row whose captions are too wide for the columns stays inside the frame, clear of the scroll bar.
    #[test]
    fn wide_rows_fit() {
        let right = W - 16.0;
        for widths in [vec![52.0, 70.0, 150.0], vec![160.0, 160.0, 160.0], vec![300.0, 40.0], vec![400.0]] {
            let row = SettingsUi::fit_row(&widths);
            assert_eq!(row.len(), widths.len());
            assert!(row.windows(2).all(|p| p[0].0 + p[0].1 < p[1].0), "{row:?}");
            assert!(row.iter().all(|b| b.0 >= WIDE_X && b.0 + b.1 <= right), "{row:?}");
            assert!(row.iter().all(|b| b.0.fract() == 0.0 && b.1.fract() == 0.0), "whole pixels: {row:?}");
        }
        // An odd room left splits into whole-pixel gaps.
        assert!(SettingsUi::fit_row(&[100.0, 100.0, 109.0]).iter().all(|b| b.0.fract() == 0.0));
        // Room enough: each button as wide as its caption (64 at least), 8 apart.
        assert_eq!(SettingsUi::fit_row(&[52.0, 70.0, 150.0]), vec![(32.0, 64.0), (104.0, 70.0), (182.0, 150.0)]);
    }

    /// The DAT Packs and Mods pages take the bar and the wheel: the list moves, the hand with it.
    #[test]
    fn mods_page_wheel() {
        use super::super::scrollbar::Msg;
        use crate::config::ModRef;
        let c = Config::default();
        let mut ui = SettingsUi::open(&c, [1280, 800]);
        ui.s.mods = (0..12).map(|k| ModRef::new(format!("p{k}"), true)).collect();
        ui.lua_names = std::collections::HashSet::new();
        ui.mods_ui = Some(super::super::modsui::Mods::empty());
        (ui.tab, ui.row, ui.col) = (PACKS, 1, 0);
        let top = |ui: &SettingsUi| ui.mods_ui.as_ref().unwrap().top;
        assert!(ui.bar(Msg::Down));
        assert_eq!((top(&ui), ui.row), (1, 2));
        assert!(ui.bar(Msg::Set(5)));
        assert_eq!(top(&ui), 5);
        assert!(!ui.bar(Msg::Down));
        assert!(ui.controls().iter().all(|c| c.0 > 5 && c.0 <= 12));
        // Scrolled from the page name, Enter there keeps the list where it is.
        ui.row = 0;
        assert!(ui.bar(Msg::Set(3)));
        ui.key(egui::Key::Enter);
        assert_eq!(top(&ui), 3);
        // The two pages share the list's top: turning to Mods (2 mods) starts it at the top, and the wheel there
        // neither panics nor leaves the cursor past the list.
        ui.s.mods.push(ModRef::new("clock", true));
        ui.s.mods.push(ModRef::new("map", true));
        ui.lua_names = ["clock".to_string(), "map".to_string()].into();
        assert!(ui.bar(Msg::Set(5)));
        ui.tab_back();
        ui.tab = MODS;
        ui.mods_ui.as_mut().unwrap().top = 9;
        assert!(!ui.bar(Msg::Up));
        let _ = ui.bar(Msg::PageUp);
        assert!(ui.row <= 2 && ui.controls().iter().all(|c| c.0 <= 2));
        ui.tab = PACKS;
        ui.key(egui::Key::Tab);
        assert_eq!((ui.tab, top(&ui)), (MODS, 0));
        ui.tab = PACKS;
        // Not while a pack is held for a move.
        ui.mods_ui.as_mut().unwrap().held = Some(ui.s.mods.clone());
        assert!(!ui.bar(Msg::Up));
    }

    #[test]
    fn plain_help() {
        assert_eq!(plain("0034: full screen or a window."), "Full screen or a window.");
        assert_eq!(plain("0001 / 0002: the window's size."), "The window's size.");
        assert_eq!(plain("The monitor to use (not retail)."), "The monitor to use.");
        assert_eq!(plain("Window: the window's shape."), "Window: the window's shape.");
    }

    /// The Background row warns (help and modern label) only while real character shadows are on.
    #[test]
    fn background_warns_with_real_shadows() {
        let mut c = Config::default();
        for shadows in [0, 1] {
            c.actor_shadows = shadows;
            let mut ui = SettingsUi::open(&c, [1280, 800]);
            let (tab, i) = (0..TABS.len())
                .find_map(|t| {
                    ui.tab = t;
                    ui.rows().iter().position(|r| r.label == "Background").map(|i| (t, i))
                })
                .expect("a Background row");
            ui.goto(tab, i + 1);
            assert_eq!(ui.help().starts_with(WARNING), shadows != 0, "{}", ui.help());
            // The modern help drops the Config numbers behind the warning too.
            let help = ui.view().help;
            assert!(!help.contains("0003"), "{help}");
            assert_eq!(help.starts_with(WARNING), shadows != 0, "{help}");
            let label = &ui.view().rows[i].label;
            assert_eq!(label.contains('\u{26a0}'), shadows != 0, "{label}");
            // Other rows never warn.
            assert!(ui.rows().iter().filter(|r| r.label != "Background").all(|r| !ui.warns(r)));
        }
    }

    /// Interface Size's steps are config::MODERN_SCALE by 5, so a first start's size (client/screen.rs) is one of them.
    #[test]
    fn interface_sizes_span_the_range() {
        let (lo, hi) = crate::config::MODERN_SCALE;
        let want: Vec<u32> = (lo..=hi).step_by(5).collect();
        assert_eq!(MODERN_SCALES.iter().map(|c| c.0).collect::<Vec<_>>(), want);
        assert!(MODERN_SCALES.iter().all(|c| c.1 == format!("{}%", c.0)));
    }

    #[test]
    fn steps_and_store() {
        let mut c = Config::default();
        let mut ui = SettingsUi::open(&c, [1280, 800]);
        // Window mode (a slider of four): Windowed -> Borderless.
        ui.goto(0, 1);
        ui.key(egui::Key::Enter);
        ui.key(egui::Key::ArrowRight);
        ui.key(egui::Key::Enter);
        assert_eq!(ui.s.tool.get("0034"), Some(&2));
        // Background (under Resolution, Monitor, Graphics Card): Same as window -> 640 x 400.
        ui.goto(1, 4);
        ui.key(egui::Key::Enter);
        ui.key(egui::Key::ArrowRight);
        ui.key(egui::Key::Escape);
        assert_eq!((ui.s.tool["0003"], ui.s.tool["0004"]), (640, 400));
        // Frame limit 300 -> 360 -> unlimited.
        ui.goto(6, 1);
        ui.key(egui::Key::Enter);
        ui.key(egui::Key::ArrowRight);
        ui.key(egui::Key::ArrowRight);
        ui.key(egui::Key::Enter);
        assert_eq!(ui.s.frame_limit, 0);
        assert!(ui.dirty);
        ui.s.store(&mut c);
        assert_eq!((c.window_mode(), c.background([1280, 800]), c.frame_limit), (2, [640, 400], 0));
        let back: Config = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
        assert_eq!(Settings::of(&back), ui.s);
    }

    /// Extras: pages as Settings (Maps, Timers, Battle, Misc.), opened on the page name; buttons pick with Left / Right
    /// and Enter; Up from the page name wraps to the last row.
    #[test]
    fn extras_buttons() {
        let c = Config::default();
        let mut ui = SettingsUi::open_kind(&c, [1280, 800], Kind::Extras);
        assert_eq!((ui.tab, ui.row), (0, 0));
        ui.key(egui::Key::ArrowLeft);
        assert_eq!(ui.tab, 3);
        ui.key(egui::Key::ArrowRight);
        // The first row is Minimap Position (the Map Overlay's rows are its mod's); Up from it to the page name, and Up
        // again wraps to the last row, Minimap Size (Small / Medium / Large): Large; then its place, top left.
        ui.key(egui::Key::ArrowDown);
        assert_eq!(ui.row, 1);
        ui.key(egui::Key::ArrowUp);
        ui.key(egui::Key::ArrowUp);
        assert_eq!(ui.row, 2);
        ui.key(egui::Key::ArrowRight);
        ui.key(egui::Key::Enter);
        assert_eq!(ui.s.minimap_size, 2);
        ui.key(egui::Key::ArrowUp);
        ui.key(egui::Key::ArrowRight);
        ui.key(egui::Key::Enter);
        assert_eq!(ui.s.minimap_dock, 1);
        // Timers: Timers Position (Left / Right / Top): the right dock.
        ui.goto(1, 1);
        ui.key(egui::Key::ArrowRight);
        ui.key(egui::Key::Enter);
        assert_eq!(ui.s.timers_dock, 1);
    }

    /// Settings: Left / Right turn the page on a slider row, move between buttons on a buttons row, and always turn
    /// it with the page modifier; the page wraps.
    #[test]
    fn pages_turn() {
        let c = Config::default();
        let mut ui = SettingsUi::open(&c, [1280, 800]);
        ui.goto(0, 1);
        ui.key(egui::Key::ArrowLeft);
        assert_eq!(ui.tab, MODS);
        ui.goto(0, 2);
        ui.key(egui::Key::ArrowRight);
        assert_eq!((ui.tab, ui.col), (0, 1));
        ui.key_mod(egui::Key::ArrowRight, true);
        assert_eq!((ui.tab, ui.row), (1, 2));
        // The page name: opened on it, Up from the first row reaches it, Left / Right there turn the page.
        let mut ui = SettingsUi::open(&c, [1280, 800]);
        assert_eq!(ui.row, 0);
        ui.goto(2, 1);
        ui.key(egui::Key::ArrowUp);
        assert_eq!(ui.row, 0);
        ui.key(egui::Key::ArrowRight);
        ui.key(egui::Key::ArrowRight);
        assert_eq!(ui.tab, 4);
    }

    /// DAT Packs: ON / OFF mark a pack; Move carries it with Up / Down, Enter places it, Escape puts the order back.
    /// Lua mods are on the Mods page only, and the packs' moves step over them.
    /// The Mods page's ON / OFF for a Lua mod kept per job shows and switches this job's (#218).
    #[test]
    fn mods_page_scoped() {
        use crate::config::ModRef;
        let c = Config::default();
        let mut ui = SettingsUi::open(&c, [1280, 800]);
        ui.s.mods = vec![ModRef { per_job: true, ..ModRef::new("clock", true) }];
        ui.s.mods[0].on.insert("WAR".into(), false);
        ui.lua_names = ["clock".to_string()].into();
        ui.mods_ui = Some(super::super::modsui::Mods::empty());
        ui.scope_at = Some(("W-Nine".into(), Some("WAR".into())));
        (ui.tab, ui.row, ui.col) = (MODS, 1, 0);
        let shown = |ui: &SettingsUi| match &ui.view().rows[0].ctl {
            VCtl::Buttons(b) => b[0].1,
            _ => panic!("buttons"),
        };
        assert!(!shown(&ui));
        ui.key(egui::Key::Enter);
        assert!(ui.dirty && shown(&ui));
        assert_eq!((ui.s.mods[0].on.get("WAR"), ui.s.mods[0].enabled), (Some(&true), true));
        ui.scope_at = Some(("W-Nine".into(), Some("WHM".into())));
        ui.col = 1;
        ui.key(egui::Key::Enter);
        assert_eq!((ui.s.mods[0].on.get("WHM"), ui.s.mods[0].enabled), (Some(&false), true));
        // Each switch starts or stops the mod at once.
        assert_eq!(ui.mod_changes.iter().filter(|c| c.1 == super::super::lua::ENABLED).count(), 2);
        // In game before the job is known there is nothing to switch: no change, the error sound.
        (ui.scope_at, ui.dirty, ui.col) = (Some(("W-Nine".into(), None)), false, 0);
        ui.mod_changes.clear();
        ui.sounds.clear();
        ui.key(egui::Key::Enter);
        assert!(!ui.dirty && ui.mod_changes.is_empty() && ui.s.mods[0].on.len() == 2);
        assert!(matches!(ui.sounds.last(), Some(Se::Error)));
    }

    #[test]
    fn mods_page() {
        use crate::config::ModRef;
        let c = Config::default();
        let mut ui = SettingsUi::open(&c, [1280, 800]);
        let m = |n: &str, on: bool| ModRef::new(n, on);
        ui.s.mods = vec![m("a", true), m("b", false), m("c", true)];
        ui.lua_names = std::collections::HashSet::new();
        ui.mods_ui = Some(super::super::modsui::Mods::empty());
        (ui.tab, ui.row, ui.col) = (PACKS, 1, 0);
        let names = |ui: &SettingsUi| ui.s.mods.iter().map(|m| m.name.clone()).collect::<Vec<_>>().join("");
        ui.key(egui::Key::ArrowRight);
        ui.key(egui::Key::Enter);
        assert!(!ui.s.mods[0].enabled && ui.dirty);
        ui.dirty = false;
        ui.key(egui::Key::ArrowRight);
        ui.key(egui::Key::Enter);
        ui.key(egui::Key::ArrowDown);
        ui.key(egui::Key::Enter);
        assert_eq!((names(&ui), ui.row, ui.dirty), ("bac".into(), 2, true));
        ui.key(egui::Key::Enter);
        ui.key(egui::Key::ArrowDown);
        assert_eq!(names(&ui), "bca");
        ui.key(egui::Key::Escape);
        assert_eq!((names(&ui), ui.row), ("bac".into(), 2));
        // Down past the last pack wraps to the page name; Left / Right there turn the page.
        ui.key(egui::Key::ArrowDown);
        ui.key(egui::Key::ArrowDown);
        assert_eq!(ui.row, 0);
        ui.key(egui::Key::ArrowRight);
        assert_eq!(ui.tab, MODS);
        // "a" a Lua mod: the Mods page holds it alone, with ON / OFF; on DAT Packs, "b" moves down past it.
        ui.lua_names.insert("a".into());
        assert_eq!((ui.mods_rows(false).0, ui.mods_cols(1)), (vec![("a".to_string(), false)], 2));
        ui.goto(PACKS, 1);
        assert_eq!(ui.mods_rows(false).0.iter().map(|r| r.0.as_str()).collect::<String>(), "bc");
        assert!(ui.mod_move(0, false));
        assert_eq!(names(&ui), "cab");
    }
}
