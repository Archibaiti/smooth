//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// When the full edge behind the islands is filled with glass.
    Dock { Off, Maximized, Always }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, how busy the drive is, or read/write speed.
    DiskShows { Free, Activity, Speed }
);
choice!(
    /// What the memory island tells next to the percentage.
    MemShows { Used, Free, UsedTotal, Commit }
);
choice!(
    /// Where the clipboard popup opens.
    ClipsAt { Bar, Cursor }
);
choice!(
    /// Size of monitoring capsules on the bar.
    StatsSize { Compact, Normal, Wide }
);
choice!(
    /// How monitoring data is visualised on the bar.
    StatsStyle { Minimal, Bars, Graphs }
);
choice!(
    /// How much detail monitoring capsules show.
    StatsDetail { Less, Normal, More }
);
choice!(
    /// What the pill displays while nothing urgent is happening.
    PillIdle { Greeting, Cat, Pulse, Pace }
);
choice!(
    /// When the idle pill shows the greeting text.
    Greet { Always, Startup, Off }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Gpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Wallpaper,
    Tray,
    ShowDesktop,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Gpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Tray,
        Island::ShowDesktop,
    ];
    /// The pill and the apps are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
    /// Hardware monitoring islands that can be merged into one capsule.
    pub fn is_stat(self) -> bool {
        matches!(self, Island::Cpu | Island::Gpu | Island::Memory | Island::Disk | Island::Network)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub stats: StatsCfg,
    pub quick: QuickCfg,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    /// `auto`, or the code of one of the languages in `i18n`.
    pub language: String,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clips_at: ClipsAt,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub album_colour: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StartFolder {
    pub name: String,
    pub apps: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    pub order: Vec<Island>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    pub hide: Hide,
    pub dock: Dock,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub disk: DiskShows,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
    /// Folders created by grouping pinned apps in Start (`"folder:<id>"` in `start_pins`).
    pub start_folders: BTreeMap<String, StartFolder>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
    /// Persistent display order of notification icons in the tray drawer and Quick settings.
    pub tray_order: Vec<String>,
    /// Show a Windows-style chevron button on the bar to open all tray icons.
    pub tray_drawer: bool,
}

impl Bar {
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            if !self.order.contains(&Island::Tray) {
                let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
                self.order.insert(at, Island::Tray);
            }
        }
    }
    pub fn pin_tray_at(&mut self, key: &str, index: usize) {
        self.tray_pins.retain(|k| k != key);
        let at = index.min(self.tray_pins.len());
        self.tray_pins.insert(at, key.to_owned());
        if !self.order.contains(&Island::Tray) {
            let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
            self.order.insert(at, Island::Tray);
        }
    }
    pub fn unpin_tray(&mut self, key: &str) {
        self.tray_pins.retain(|k| k != key);
    }
    pub fn move_tray_order(&mut self, visible: &[String], key: &str, target: &str) {
        if key == target {
            return;
        }
        for k in visible {
            if !self.tray_order.iter().any(|x| x == k) {
                self.tray_order.push(k.clone());
            }
        }
        if let (Some(a), Some(b)) = (self.tray_order.iter().position(|k| k == key), self.tray_order.iter().position(|k| k == target)) {
            crate::layout::move_item(&mut self.tray_order, a, b);
        }
    }

    pub const FOLDER_PREFIX: &'static str = "folder:";
    pub fn folder_id(entry: &str) -> Option<&str> {
        entry.strip_prefix(Self::FOLDER_PREFIX)
    }
    pub fn folder_token(fid: &str) -> String {
        format!("{}{fid}", Self::FOLDER_PREFIX)
    }
    pub fn folder_of_app(&self, app_id: &str) -> Option<String> {
        let pins = self.start_pins.as_deref()?;
        for entry in pins {
            if let Some(fid) = Self::folder_id(entry) {
                if self.start_folders.get(fid).is_some_and(|f| f.apps.iter().any(|a| a == app_id)) {
                    return Some(fid.to_string());
                }
            }
        }
        None
    }
    pub fn has_start_pin(&self, fallback: &[String], app_id: &str) -> bool {
        let pins = self.start_pins.as_deref().unwrap_or(fallback);
        pins.iter().any(|entry| {
            entry == app_id
                || Self::folder_id(entry).is_some_and(|fid| self.start_folders.get(fid).is_some_and(|f| f.apps.iter().any(|a| a == app_id)))
        })
    }
    pub fn ensure_start_pins(&mut self, fallback: &[String]) -> &mut Vec<String> {
        self.start_pins.get_or_insert_with(|| fallback.to_vec())
    }
    pub fn pin_to_start(&mut self, fallback: &[String], id: &str) {
        if self.has_start_pin(fallback, id) {
            return;
        }
        self.ensure_start_pins(fallback).push(id.to_owned());
    }
    pub fn unpin_from_start(&mut self, fallback: &[String], id: &str) {
        self.ensure_start_pins(fallback).retain(|p| p != id);
        for f in self.start_folders.values_mut() {
            f.apps.retain(|a| a != id);
        }
        self.cleanup_start_folders();
    }
    pub fn move_start_entry(&mut self, fallback: &[String], key: &str, target: &str, after: bool) {
        let pins = self.ensure_start_pins(fallback);
        move_relative(pins, key, target, after);
    }
    pub fn group_start_apps(&mut self, fallback: &[String], dragged: &str, onto: &str, default_name: &str) -> Option<String> {
        if dragged == onto || Self::folder_id(dragged).is_some() {
            return None;
        }
        self.ensure_start_pins(fallback);
        if let Some(fid) = Self::folder_id(onto) {
            let fid = fid.to_string();
            if !self.start_folders.contains_key(&fid) {
                return None;
            }
            if let Some(pins) = &mut self.start_pins {
                pins.retain(|p| p != dragged);
            }
            if let Some(folder) = self.start_folders.get_mut(&fid) {
                if !folder.apps.iter().any(|a| a == dragged) {
                    folder.apps.push(dragged.to_owned());
                }
            }
            return Some(fid);
        }
        let pins = self.start_pins.as_mut()?;
        let onto_pos = pins.iter().position(|p| p == onto)?;
        let fid = (1u32..).map(|n| n.to_string()).find(|id| !self.start_folders.contains_key(id))?;
        let token = Self::folder_token(&fid);
        pins[onto_pos] = token;
        pins.retain(|p| p != dragged);
        self.start_folders.insert(fid.clone(), StartFolder { name: default_name.to_owned(), apps: vec![onto.to_owned(), dragged.to_owned()] });
        Some(fid)
    }
    pub fn move_in_folder(&mut self, fid: &str, app: &str, target: &str, after: bool) {
        if let Some(folder) = self.start_folders.get_mut(fid) {
            move_relative(&mut folder.apps, app, target, after);
        }
    }
    /// Moves `app` out of `fid` right after the folder token. Returns `true` if `fid` still exists.
    pub fn remove_from_folder(&mut self, fallback: &[String], fid: &str, app: &str) -> bool {
        self.ensure_start_pins(fallback);
        let Some(folder) = self.start_folders.get_mut(fid) else { return false };
        let had = folder.apps.iter().any(|a| a == app);
        folder.apps.retain(|a| a != app);
        if had {
            let token = Self::folder_token(fid);
            if let Some(pins) = &mut self.start_pins {
                if !pins.iter().any(|p| p == app) {
                    let at = pins.iter().position(|p| p == &token).map_or(pins.len(), |i| i + 1);
                    pins.insert(at, app.to_owned());
                }
            }
        }
        self.cleanup_start_folders();
        self.start_folders.contains_key(fid)
    }
    pub fn rename_folder(&mut self, fid: &str, name: String) {
        if let Some(folder) = self.start_folders.get_mut(fid) {
            folder.name = name;
        }
    }
    pub fn ungroup_folder(&mut self, fallback: &[String], fid: &str) {
        self.ensure_start_pins(fallback);
        let Some(folder) = self.start_folders.remove(fid) else { return };
        let token = Self::folder_token(fid);
        if let Some(pins) = &mut self.start_pins {
            if let Some(pos) = pins.iter().position(|p| p == &token) {
                pins.remove(pos);
                let mut at = pos;
                for app in folder.apps {
                    if !pins.iter().any(|p| p == &app) {
                        pins.insert(at, app);
                        at += 1;
                    }
                }
            }
        }
    }
    fn cleanup_start_folders(&mut self) {
        let Some(pins) = self.start_pins.take() else {
            self.start_folders.clear();
            return;
        };
        let mut out: Vec<String> = Vec::with_capacity(pins.len());
        let mut keep = std::collections::HashSet::new();
        for entry in pins {
            if let Some(fid) = Self::folder_id(&entry) {
                let len = self.start_folders.get(fid).map_or(0, |f| f.apps.len());
                match len {
                    0 => {}
                    1 => {
                        if let Some(app) = self.start_folders.remove(fid).and_then(|mut f| f.apps.pop()) {
                            if !out.contains(&app) {
                                out.push(app);
                            }
                        }
                    }
                    _ => {
                        if keep.insert(fid.to_string()) {
                            out.push(entry);
                        }
                    }
                }
            } else if !out.contains(&entry) {
                out.push(entry);
            }
        }
        self.start_folders.retain(|k, _| keep.contains(k));
        self.start_pins = Some(out);
    }
}

fn move_relative(v: &mut Vec<String>, key: &str, target: &str, after: bool) {
    if key == target {
        return;
    }
    let Some(from) = v.iter().position(|x| x == key) else { return };
    if !v.iter().any(|x| x == target) {
        return;
    }
    let item = v.remove(from);
    if let Some(t) = v.iter().position(|x| x == target) {
        let at = if after { t + 1 } else { t };
        v.insert(at, item);
    } else {
        v.insert(from, item);
    }
}

impl Bar {
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StatsCfg {
    /// Combine enabled monitoring islands into one capsule.
    pub combined: bool,
    pub size: StatsSize,
    pub style: StatsStyle,
    pub detail: StatsDetail,
    pub gpu_load: bool,
    pub gpu_temp: bool,
    pub gpu_vram: bool,
    pub gpu_power: bool,
    pub gpu_clock: bool,
    pub cpu_freq: bool,
    pub cpu_procs: bool,
    pub cpu_uptime: bool,
    pub mem_shows: MemShows,
    pub net_up: bool,
    pub net_totals: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QuickCfg {
    pub wifi: bool,
    pub bluetooth: bool,
    pub sound: bool,
    pub power: bool,
    pub brightness: bool,
    pub volume: bool,
    pub quiet: bool,
    pub focus: bool,
    pub theme: bool,
    pub screenshot: bool,
    pub picker: bool,
    pub night_light: bool,
    pub cast: bool,
    pub accessibility: bool,
    pub tray: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub idle: PillIdle,
    pub greet: Greet,
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    /// Read what the Claude app and Claude Code tell.
    pub claude: bool,
    pub codex: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: crate::i18n::AUTO.into(),
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            clips_at: ClipsAt::Bar,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: false,
            updates: true,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            accent: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            marquee: true,
            album_colour: true,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            order: vec![Disk, Memory, Cpu, Status, Pill, Apps, Ai],
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            hide: Hide::Never,
            dock: Dock::Off,
            reserve_space: true,
            icon_size: 26.0,
            magnify: true,
            middle_click_closes: false,
            labels: true,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
            start_folders: BTreeMap::new(),
            tray_pins: vec![],
            tray_order: vec![],
            tray_drawer: false,
        }
    }
}
impl Default for StatsCfg {
    fn default() -> Self {
        Self {
            combined: false,
            size: StatsSize::Normal,
            style: StatsStyle::Graphs,
            detail: StatsDetail::Normal,
            gpu_load: true,
            gpu_temp: true,
            gpu_vram: true,
            gpu_power: false,
            gpu_clock: false,
            cpu_freq: false,
            cpu_procs: false,
            cpu_uptime: false,
            mem_shows: MemShows::Used,
            net_up: true,
            net_totals: false,
        }
    }
}
impl Default for QuickCfg {
    fn default() -> Self {
        Self {
            wifi: true,
            bluetooth: true,
            sound: true,
            power: true,
            brightness: true,
            volume: true,
            quiet: true,
            focus: true,
            theme: true,
            screenshot: true,
            picker: true,
            night_light: true,
            cast: true,
            accessibility: true,
            tray: true,
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { idle: PillIdle::Greeting, greet: Greet::Always, media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self { t3: true, claude: true, codex: true, sources: vec![], number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: true, accounts: BTreeMap::new() }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            stats: section(&t, "stats"),
            quick: section(&t, "quick"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
        };
        c.repair();
        c
    }
    /// Does anything need the notifications of other programs? If not, nobody reads them.
    pub fn reads_notifications(&self) -> bool {
        self.home.notifications || self.alerts.in_pill || self.alerts.codes
    }
    pub fn repair(&mut self) {
        // A language this version does not have, from a newer one or a typo, follows the system.
        if crate::i18n::find(&self.general.language).is_none() {
            self.general.language = crate::i18n::AUTO.into();
        }
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
        self.bar.cleanup_start_folders();
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert!(!c.bar.order.contains(&Island::ShowDesktop));
        c.bar.order.push(Island::ShowDesktop);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn tray_drag_helpers_preserve_offline_order_and_pin_positions() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        c.bar.tray_order = vec!["offline".into(), "a".into(), "b".into()];
        let visible = vec!["a".into(), "b".into(), "c".into()];
        c.bar.move_tray_order(&visible, "c", "a");
        assert_eq!(c.bar.tray_order, ["offline", "c", "a", "b"]);
        c.bar.move_tray_order(&visible, "a", "a");
        assert_eq!(c.bar.tray_order, ["offline", "c", "a", "b"]);
        c.bar.pin_tray_at("b", 0);
        c.bar.pin_tray_at("a", 0);
        c.bar.pin_tray_at("c", 1);
        assert_eq!(c.bar.tray_pins, ["a", "c", "b"]);
        c.bar.pin_tray_at("b", 0);
        assert_eq!(c.bar.tray_pins, ["b", "a", "c"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.unpin_tray("a");
        assert_eq!(c.bar.tray_pins, ["b", "c"]);
    }
    #[test]
    fn start_folders_group_reorder_rename_remove_and_round_trip() {
        let fallback = vec!["a".into(), "b".into(), "c".into(), "d".into()];
        let mut c = Config::default();
        c.bar.move_start_entry(&fallback, "d", "a", false);
        assert_eq!(c.bar.start_pins.as_deref().unwrap(), ["d", "a", "b", "c"]);
        c.bar.move_start_entry(&fallback, "d", "b", true);
        assert_eq!(c.bar.start_pins.as_deref().unwrap(), ["a", "b", "d", "c"]);

        let fid = c.bar.group_start_apps(&fallback, "b", "a", "Work").unwrap();
        assert_eq!(fid, "1");
        assert_eq!(c.bar.start_pins.as_deref().unwrap(), ["folder:1", "d", "c"]);
        assert_eq!(c.bar.start_folders["1"].apps, ["a", "b"]);
        assert!(c.bar.has_start_pin(&fallback, "a"));
        assert_eq!(c.bar.folder_of_app("b").as_deref(), Some("1"));

        c.bar.group_start_apps(&fallback, "c", "folder:1", "Work");
        assert_eq!(c.bar.start_folders["1"].apps, ["a", "b", "c"]);
        assert_eq!(c.bar.start_pins.as_deref().unwrap(), ["folder:1", "d"]);

        c.bar.move_in_folder("1", "c", "a", false);
        assert_eq!(c.bar.start_folders["1"].apps, ["c", "a", "b"]);
        c.bar.rename_folder("1", "Tools".into());
        assert_eq!(c.bar.start_folders["1"].name, "Tools");

        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);

        // Removing down to 2 keeps the folder; down to 1 unwraps it.
        assert!(c.bar.remove_from_folder(&fallback, "1", "c"));
        assert_eq!(c.bar.start_pins.as_deref().unwrap(), ["folder:1", "c", "d"]);
        assert!(!c.bar.remove_from_folder(&fallback, "1", "a"));
        assert!(c.bar.start_folders.is_empty());
        assert_eq!(c.bar.start_pins.as_deref().unwrap(), ["b", "a", "c", "d"]);

        // Re-group, ungroup in place, and unpin from inside a folder.
        let fid2 = c.bar.group_start_apps(&fallback, "c", "b", "Dev").unwrap();
        c.bar.ungroup_folder(&fallback, &fid2);
        assert!(c.bar.start_folders.is_empty());
        assert_eq!(c.bar.start_pins.as_deref().unwrap(), ["b", "c", "a", "d"]);

        let fid3 = c.bar.group_start_apps(&fallback, "c", "b", "Dev").unwrap();
        assert_eq!(c.bar.folder_of_app("b").as_deref(), Some(fid3.as_str()));
        c.bar.unpin_from_start(&fallback, "b");
        assert!(c.bar.start_folders.is_empty());
        assert_eq!(c.bar.start_pins.as_deref().unwrap(), ["c", "a", "d"]);
    }
    #[test]
    fn languages_round_trip() {
        for lang in ["auto", "en", "pl", "ru"] {
            let c = Config::parse(&format!("[general]\nlanguage = \"{lang}\"\n"));
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
            assert_eq!(c.general.language, lang);
        }
        assert_eq!(Config::parse("[general]\nlanguage = \"unknown\"\n").general.language, "auto");
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
}
