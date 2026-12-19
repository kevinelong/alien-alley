//! Simulation and world rendering.
//!
//! This is the part that answers "what happens next". It is a direct port of
//! the rules in the 1994 Turbo C source (`ALIEN3.C`), with the frame-based
//! constants converted to pixels per second so the feel does not depend on the
//! monitor's refresh rate.
//!
//! ## Map from the original to this file
//! * `InitMap` / `ScrollScreen`  -> `seed_map` / `step_background` / `draw_starfield`
//! * `MoveSprites`               -> `update_play` (hero, bolts, aliens, spawns)
//! * `CheckCollisions`           -> the collision block in `update_play`
//! * `CreateExplosion`           -> `explode` + `step_booms`
//! * `DrawSprites`, `DrawStatus` -> `draw_play` / `draw_hud`
//!
//! ## Coordinate system
//! Origin is the top-left of a 320x200 virtual screen, y grows downward. The
//! playfield is the top 170 pixels; the bottom 30 are the status panel. Sprite
//! positions are centres, matching `OriginX = Width / 2` in the original.
//!
//! ## Deliberate differences
//! * Collisions use radii instead of bitmap masks. The original's per-pixel
//!   mask test is preserved in spirit but 32x31 sprites do not need it, and
//!   circles are cheaper on mobile.
//! * Shields follow the 1994 rule (five segments, one lost per hit). The 2026
//!   QB64 port rebalanced this to 80 points with 5 damage per hit; we did not
//!   adopt that.
//! * Input, audio and scaling live in `main.rs`; this module never touches the
//!   window, so the simulation stays testable and portable.

use macroquad::prelude::*;

use crate::assets::{Audio, Gfx};

pub(crate) const W: f32 = 320.0;
pub(crate) const H: f32 = 200.0;
const PLAY_H: f32 = 170.0; // status bar occupies the bottom 30 px
const TILE: f32 = 32.0;
const COLS: usize = 10;
const MAP_ROWS: usize = 8; // wraps; 8*32 = 256 > 170 + 32

const HERO_SPEED: f32 = 150.0;
const HERO_BOLT_SPEED: f32 = 300.0;
const ALIEN_BOLT_SPEED: f32 = 200.0;
const SCROLL_SPEED: f32 = 70.0; // 2 lines/frame at the original ~35 Hz
const GUN_BLINK: f32 = 1.0 / 7.0;
const DEATH_DELAY: f32 = 1.0;
const EXPLOSION_FRAME_TIME: f32 = 0.045;
const POWERUP_FALL: f32 = 45.0;
const RAPID_TIME: f32 = 8.0;
const RAPID_COOLDOWN: f32 = 0.085;
const SHIELD_TIME: f32 = 4.0;
const BOMB_TIME: f32 = 3.0;
const WAVE_QUOTA: u32 = 8;
const BOSS_EVERY: u32 = 5;
const FLASH_TIME: f32 = 0.14;
const FLASH_ALPHA: f32 = 0.28;
const ENRAGED_Y: f32 = 120.0;
const WAVE_BANNER_Y: f32 = 24.0;
const INTRO_PAGE_TIME: f32 = 3.0;
const HS_LEN: usize = 10;
const HS_NAME_MAX: usize = 20;
const HS_COLOR: Color = Color::new(1.0, 0.906, 0.294, 1.0);   // palette 2
const INTRO_COLOR: Color = Color::new(1.0, 0.827, 0.153, 1.0); // palette 4
const ENTRY_COLOR: Color = Color::new(1.0, 0.780, 0.0, 1.0);   // palette 9

const ENTRY_KEYS: [[&str; 10]; 4] = [
    ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J"],
    ["K", "L", "M", "N", "O", "P", "Q", "R", "S", "T"],
    ["U", "V", "W", "X", "Y", "Z", "0", "1", "2", "3"],
    ["4", "5", "6", "7", "8", "9", "SPC", "DEL", "OK", ""],
];

fn entry_key_rect(row: usize, col: usize) -> (f32, f32, f32, f32) {
    (21.0 + col as f32 * 28.0, 62.0 + row as f32 * 22.0, 26.0, 18.0)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum State {
    Intro,
    Title,
    Play,
    Scores,
    Entry,
}

#[derive(Clone)]
pub(crate) struct HighScore {
    pub name: String,
    pub score: u32,
}

fn scores_path() -> std::path::PathBuf {
    #[cfg(target_os = "android")]
    {
        // Android's current_exe() is the runtime binary under /system; TMPDIR
        // is the app's writable cache directory.
        return std::env::temp_dir().join("AAHSCORE.DAT");
    }
    #[cfg(not(target_os = "android"))]
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("AAHSCORE.DAT")))
        .unwrap_or_else(|| std::path::PathBuf::from("AAHSCORE.DAT"))
}

fn default_scores() -> Vec<HighScore> {
    let names = [
        "George Washington",
        "John Adams",
        "Thomas Jefferson",
        "James Madison",
        "James Monroe",
        "John Quincy Adams",
        "Andrew Jackson",
        "Martin Van Buren",
        "William H. Harrison",
        "John Tyler",
    ];
    names
        .iter()
        .enumerate()
        .map(|(i, n)| HighScore {
            name: (*n).to_string(),
            score: 100 - 10 * i as u32,
        })
        .collect()
}

/// Original file format: 10 lines of `%-20s %d`.
fn load_scores() -> Vec<HighScore> {
    load_scores_from(&scores_path())
}

fn load_scores_from(path: &std::path::Path) -> Vec<HighScore> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(_) => return default_scores(),
    };
    let mut out = Vec::with_capacity(HS_LEN);
    for line in text.lines().take(HS_LEN) {
        if line.len() < 21 {
            return default_scores();
        }
        let name = line[..HS_NAME_MAX].trim_end().to_string();
        let score = match line[HS_NAME_MAX..].trim().parse::<u32>() {
            Ok(v) => v,
            Err(_) => return default_scores(),
        };
        out.push(HighScore { name, score });
    }
    if out.len() != HS_LEN {
        return default_scores();
    }
    out
}

fn save_scores(scores: &[HighScore]) {
    save_scores_to(&scores_path(), scores);
}

fn save_scores_to(path: &std::path::Path, scores: &[HighScore]) {
    let mut text = String::new();
    for h in scores.iter().take(HS_LEN) {
        text.push_str(&format!("{:<20} {}\n", h.name, h.score));
    }
    let _ = std::fs::write(path, text);
}

#[derive(Clone, Copy)]
struct HeroBolt {
    x: f32,
    y: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum AlienKind {
    Grunt = 0,
    Scout = 1,
    Raider = 2,
    Bomber = 3,
}

impl AlienKind {
    fn points(self) -> u32 {
        match self {
            Self::Grunt => 10,
            Self::Scout => 15,
            Self::Raider => 20,
            Self::Bomber => 30,
        }
    }

    fn fall(self) -> f32 {
        match self {
            Self::Grunt => 100.0,
            Self::Scout => 132.0,
            Self::Raider => 114.0,
            Self::Bomber => 76.0,
        }
    }

    fn drift(self) -> f32 {
        match self {
            Self::Grunt => 100.0,
            Self::Scout => 155.0,
            Self::Raider => 122.0,
            Self::Bomber => 62.0,
        }
    }

    fn fire_lock(self) -> f32 {
        match self {
            Self::Grunt => 1.7,
            Self::Scout => 2.2,
            Self::Raider => 1.3,
            Self::Bomber => 1.9,
        }
    }

    fn fire_chance(self, near: bool) -> f32 {
        match (self, near) {
            (Self::Grunt, true) => 0.30,
            (Self::Grunt, false) => 0.15,
            (Self::Scout, true) => 0.18,
            (Self::Scout, false) => 0.10,
            (Self::Raider, true) => 0.38,
            (Self::Raider, false) => 0.22,
            (Self::Bomber, true) => 0.30,
            (Self::Bomber, false) => 0.18,
        }
    }

    fn hp(self) -> i32 {
        if self == Self::Bomber { 2 } else { 1 }
    }

    fn drop_chance(self) -> f32 {
        match self {
            Self::Grunt => 0.10,
            Self::Scout => 0.16,
            Self::Raider => 0.22,
            Self::Bomber => 0.35,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Formation {
    Vee,
    Pincer,
    Escort,
    Swarm,
}

impl Formation {
    fn for_wave(wave: u32) -> Self {
        match wave % 4 {
            2 => Self::Pincer,
            3 => Self::Escort,
            0 => Self::Swarm,
            _ => Self::Vee,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Vee => "VEE",
            Self::Pincer => "PINCER",
            Self::Escort => "ESCORT",
            Self::Swarm => "SWARM",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PowerUpKind {
    Shield = 0,
    Rapid = 1,
    Bomb = 2,
}

#[derive(Clone, Copy)]
struct PowerUp {
    kind: PowerUpKind,
    x: f32,
    y: f32,
    t: f32,
}

#[derive(Clone, Copy)]
struct PickupFx {
    kind: PowerUpKind,
    x: f32,
    y: f32,
    t: f32,
}

#[derive(Clone, Copy)]
struct PickupToast {
    kind: PowerUpKind,
    t: f32,
}

#[derive(Clone, Copy)]
struct Alien {
    kind: AlienKind,
    hp: i32,
    hit_t: f32,
    x: f32,
    y: f32,
    vx: f32,
    drift_t: f32,
    fire_t: f32,
}

struct AlienBolt {
    x: f32,
    y: f32,
    vx: f32,
}

#[derive(Clone, Copy)]
struct Spark {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    t: f32,
    color: Color,
}

struct Boom {
    x: f32,
    y: f32,
    t: f32,
}

#[derive(Clone, Copy)]
struct Planet {
    x: f32,
    y: f32,
    vy: f32,
    scale: f32,
}

#[derive(Clone, Copy)]
struct Boss {
    x: f32,
    y: f32,
    vx: f32,
    hp: i32,
    max_hp: i32,
    fire_t: f32,
    hit_t: f32,
    phase: u8,
}

pub(crate) struct Game {
    pub(crate) state: State,
    map: [u8; COLS * MAP_ROWS],
    scroll: f32,
    hero_x: f32,
    hero_y: f32,
    shields: i32,
    pub(crate) score: u32,
    intro_page: u8,
    intro_t: f32,
    highscores: Vec<HighScore>,
    entry_slot: usize,
    entry_text: String,
    hero_bolts: Vec<HeroBolt>,
    aliens: Vec<Alien>,
    alien_bolts: Vec<AlienBolt>,
    powerups: Vec<PowerUp>,
    pickup_fx: Vec<PickupFx>,
    pickup_toast: Option<PickupToast>,
    booms: Vec<Boom>,
    spawn_t: f32,
    rapid_t: f32,
    shield_t: f32,
    bomb_t: f32,
    fire_cd: f32,
    demo_mode: bool,
    planet_demo: bool,
    demo_t: f32,
    demo_wave: bool,
    wave: u32,
    wave_spawned: u32,
    wave_banner_t: f32,
    formation: Formation,
    combo: u32,
    combo_t: f32,
    boss: Option<Boss>,
    boss_phase_t: f32,
    sparks: Vec<Spark>,
    hitstop: f32,
    flash_t: f32,
    flash_red: bool,
    planets: Vec<Planet>,
    blink_t: f32,
    blink: bool,
    dying: f32,
    rng: u64,
    touch_last: Option<Vec2>,
    touch_fire: bool,
    touch_keyboard: bool,
    last_tap_event: Option<(f64, Vec2)>,
}

fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn fire_requested(pressed: bool, held: bool, rapid_active: bool, cooldown: f32) -> bool {
    pressed || (rapid_active && held && cooldown <= 0.0)
}

fn demo_alien(kind: AlienKind, x: f32, y: f32) -> Alien {
    Alien {
        kind,
        hp: kind.hp(),
        hit_t: 0.0,
        x,
        y,
        vx: 0.0,
        drift_t: 99.0,
        fire_t: 99.0,
    }
}

impl Game {
    pub(crate) fn new(seed: u64) -> Self {
        let mut g = Self {
            state: State::Intro,
            map: [0; COLS * MAP_ROWS],
            scroll: 0.0,
            hero_x: W / 2.0,
            hero_y: 85.0,
            shields: 5,
            score: 0,
            intro_page: 0,
            intro_t: 0.0,
            highscores: load_scores(),
            entry_slot: 0,
            entry_text: String::new(),
            hero_bolts: Vec::with_capacity(12),
            aliens: Vec::with_capacity(5),
            alien_bolts: Vec::with_capacity(24),
            powerups: Vec::with_capacity(4),
            pickup_fx: Vec::with_capacity(4),
            pickup_toast: None,
            booms: Vec::with_capacity(8),
            spawn_t: 1.2,
            rapid_t: 0.0,
            shield_t: 0.0,
            bomb_t: 0.0,
            fire_cd: 0.0,
            demo_mode: false,
            planet_demo: false,
            demo_t: 0.0,
            demo_wave: false,
            wave: 1,
            wave_spawned: 0,
            wave_banner_t: 0.0,
            formation: Formation::Vee,
            combo: 0,
            combo_t: 0.0,
            boss: None,
            boss_phase_t: 0.0,
            sparks: Vec::with_capacity(32),
            hitstop: 0.0,
            flash_t: 0.0,
            flash_red: false,
            planets: Vec::with_capacity(2),
            blink_t: 0.0,
            blink: false,
            dying: 0.0,
            rng: seed | 1,
            touch_last: None,
            touch_fire: false,
            touch_keyboard: false,
            last_tap_event: None,
        };
        g.seed_map();
        g
    }

    fn rand(&mut self) -> f32 {
        self.rng = mix64(self.rng);
        (self.rng >> 40) as f32 / (1u64 << 24) as f32
    }

    fn rand_range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.rand()
    }

    /// InitMap(): 2% earth, 28% stars2, 70% stars1.
    fn seed_map(&mut self) {
        // Advance a local copy of the RNG: self.map is borrowed mutably.
        let mut rng = self.rng;
        for cell in self.map.iter_mut() {
            rng = mix64(rng);
            let r = (rng >> 40) as f32 / (1u64 << 24) as f32;
            *cell = if r < 0.30 { 1 } else { 0 };
        }
        self.rng = rng;
    }

    /// Match the original: save the table on exit as well as after entry.
    pub(crate) fn persist(&self) {
        save_scores(&self.highscores);
    }

    pub(crate) fn show_title(&mut self) {
        self.state = State::Title;
    }

    pub(crate) fn show_scores(&mut self) {
        self.state = State::Scores;
    }

    /// Test/screenshot helper: enter the name-entry screen with a qualifying score.
    pub(crate) fn demo_entry(&mut self) {
        self.score = 120;
        self.begin_entry();
    }

    fn qualifies(&self) -> bool {
        self.score > self.highscores[HS_LEN - 1].score
    }

    fn begin_entry(&mut self) {
        let pos = self
            .highscores
            .iter()
            .position(|h| self.score > h.score)
            .unwrap_or(HS_LEN - 1);
        self.highscores.insert(
            pos,
            HighScore {
                name: String::new(),
                score: self.score,
            },
        );
        self.highscores.truncate(HS_LEN);
        self.entry_slot = pos;
        self.entry_text.clear();
        self.touch_keyboard = cfg!(target_os = "android");
        self.state = State::Entry;
    }

    /// Demo/testing override; default is five.
    pub(crate) fn set_shields(&mut self, n: i32) {
        self.shields = n.clamp(1, 5);
    }

    pub(crate) fn start(&mut self) {
        self.hero_x = W / 2.0;
        self.hero_y = 85.0;
        self.shields = 5;
        self.score = 0;
        self.hero_bolts.clear();
        self.aliens.clear();
        self.alien_bolts.clear();
        self.powerups.clear();
        self.pickup_fx.clear();
        self.pickup_toast = None;
        self.booms.clear();
        self.scroll = 0.0;
        self.spawn_t = 1.2;
        self.rapid_t = 0.0;
        self.shield_t = 0.0;
        self.bomb_t = 0.0;
        self.fire_cd = 0.0;
        self.demo_mode = false;
        self.planet_demo = false;
        self.demo_t = 0.0;
        self.demo_wave = false;
        self.wave = 1;
        self.wave_spawned = 0;
        self.wave_banner_t = 1.6;
        self.formation = Formation::Vee;
        self.combo = 0;
        self.combo_t = 0.0;
        self.boss = None;
        self.boss_phase_t = 0.0;
        self.sparks.clear();
        self.hitstop = 0.0;
        self.flash_t = 0.0;
        self.flash_red = false;
        self.planets = vec![
            Planet { x: 265.0, y: 52.0, vy: SCROLL_SPEED * 0.52, scale: 1.0 },
            Planet { x: 64.0, y: -24.0, vy: SCROLL_SPEED * 0.34, scale: 0.72 },
        ];
        self.dying = 0.0;
        self.seed_map();
        self.state = State::Play;
    }

    fn explode(&mut self, x: f32, y: f32) {
        if self.booms.len() < 8 {
            self.booms.push(Boom { x, y, t: 0.0 });
        }
    }

    fn award_kill(&mut self, points: u32) {
        self.combo = self.combo.saturating_add(1);
        self.combo_t = 3.5;
        let mult = self.combo.clamp(1, 5);
        self.score = self.score.saturating_add(points.saturating_mul(mult));
    }

    fn spawn_boss(&mut self) {
        let tier = (self.wave / BOSS_EVERY).max(1) as i32;
        let hp = 20 + (tier - 1) * 10;
        self.boss = Some(Boss {
            x: W * 0.5,
            y: 60.0,
            vx: 55.0,
            hp,
            max_hp: hp,
            fire_t: 1.0,
            hit_t: 0.0,
            phase: 1,
        });
        self.wave_spawned = WAVE_QUOTA;
        self.boss_phase_t = 0.0;
    }

    fn spawn_wave_slot(&mut self) {
        let slot = self.wave_spawned as usize;
        let (kind, x, y) = match self.formation {
            Formation::Vee => {
                const OFFSETS: [f32; 8] = [-64.0, -32.0, 32.0, 64.0, -96.0, 96.0, -16.0, 16.0];
                let kind = if slot % 3 == 0 { AlienKind::Scout } else { AlienKind::Grunt };
                (kind, W * 0.5 + OFFSETS[slot % 8], -16.0 - (slot / 2) as f32 * 18.0)
            }
            Formation::Pincer => {
                let kind = if slot % 2 == 0 { AlienKind::Raider } else { AlienKind::Scout };
                let x = if slot % 2 == 0 { 32.0 } else { W - 32.0 };
                (kind, x, -16.0 - (slot / 2) as f32 * 20.0)
            }
            Formation::Escort => {
                let kind = match slot {
                    0 => AlienKind::Bomber,
                    1 | 2 => AlienKind::Scout,
                    5 | 6 => AlienKind::Raider,
                    _ => AlienKind::Grunt,
                };
                let x = match slot {
                    0 => W * 0.5,
                    1 => 92.0,
                    2 => W - 92.0,
                    3 => 55.0,
                    4 => W - 55.0,
                    5 => W * 0.5 - 60.0,
                    6 => W * 0.5 + 60.0,
                    _ => W * 0.5,
                };
                (kind, x, -16.0 - (slot / 2) as f32 * 16.0)
            }
            Formation::Swarm => {
                let roll = self.rand();
                let kind = if roll < 0.62 {
                    AlienKind::Scout
                } else if roll < 0.88 {
                    AlienKind::Grunt
                } else {
                    AlienKind::Raider
                };
                let x = self.rand_range(24.0, W - 24.0);
                (kind, x, -16.0 - slot as f32 * 10.0)
            }
        };
        let vx = self.rand_range(-1.0, 1.0) * kind.drift();
        let fire_t = self.rand_range(0.8, 1.8);
        let drift_t = self.rand_range(0.6, 1.0);
        self.aliens.push(Alien {
            kind,
            hp: kind.hp(),
            hit_t: 0.0,
            x,
            y,
            vx,
            drift_t,
            fire_t,
        });
        self.wave_spawned += 1;
    }

    fn advance_wave(&mut self) {
        self.wave += 1;
        self.wave_spawned = 0;
        self.wave_banner_t = 1.8;
        self.formation = Formation::for_wave(self.wave);
        self.spawn_t = 0.8;
        if self.wave % BOSS_EVERY == 0 {
            self.spawn_boss();
        }
    }

    pub(crate) fn demo_overlays(&mut self) {
        self.start();
        self.wave = 5;
        self.wave_banner_t = 1.8;
        self.hero_x = 55.0;
        self.hero_y = 150.0;
        self.combo = 4;
        self.combo_t = 3.0;
        self.spawn_t = 9999.0;
        self.aliens.clear();
        self.powerups.clear();
        self.boss = Some(Boss {
            x: W * 0.5,
            y: 60.0,
            vx: 55.0,
            hp: 12,
            max_hp: 20,
            fire_t: 99.0,
            hit_t: 0.0,
            phase: 1,
        });
        self.pickup_toast = Some(PickupToast {
            kind: PowerUpKind::Rapid,
            t: 0.0,
        });
    }

    pub(crate) fn demo_planet(&mut self) {
        self.start();
        self.demo_mode = true;
        self.planet_demo = true;
        self.spawn_t = 9999.0;
        self.aliens.clear();
        self.powerups.clear();
        self.boss = None;
        self.wave_banner_t = 0.0;
        self.combo = 0;
        self.pickup_toast = None;
        self.hero_x = W * 0.5;
        self.hero_y = 150.0;
        self.planets = vec![
            Planet { x: 265.0, y: 10.0, vy: SCROLL_SPEED * 0.52, scale: 1.0 },
            Planet { x: 64.0, y: -28.0, vy: SCROLL_SPEED * 0.34, scale: 0.72 },
        ];
    }

    fn maybe_drop(&mut self, kind: AlienKind, x: f32, y: f32) {
        if self.rand() >= kind.drop_chance() {
            return;
        }
        let roll = self.rand();
        let pkind = if roll < 0.45 {
            PowerUpKind::Shield
        } else if roll < 0.80 {
            PowerUpKind::Rapid
        } else {
            PowerUpKind::Bomb
        };
        self.powerups.push(PowerUp {
            kind: pkind,
            x,
            y,
            t: 0.0,
        });
    }

    fn apply_powerup(&mut self, kind: PowerUpKind) -> bool {
        match kind {
            PowerUpKind::Shield => {
                self.shields = (self.shields + 1).min(5);
                self.shield_t = SHIELD_TIME;
                false
            }
            PowerUpKind::Rapid => {
                self.rapid_t = RAPID_TIME;
                false
            }
            PowerUpKind::Bomb => {
                self.flash_t = 0.12;
                self.flash_red = false;
                self.hitstop = 0.06;
                self.bomb_t = BOMB_TIME;
                let aliens = std::mem::take(&mut self.aliens);
                let mut gained = 0;
                for a in aliens {
                    self.explode(a.x, a.y);
                    gained += a.kind.points();
                }
                self.score = self.score.saturating_add(gained);
                self.alien_bolts.clear();
                gained > 0
            }
        }
    }

    /// Debug scenes for the formation/boss juice pass.
    pub(crate) fn demo_scene(&mut self, scene: &str) {
        self.start();
        self.demo_mode = true;
        self.planet_demo = true;
        self.spawn_t = 9999.0;
        self.aliens.clear();
        self.powerups.clear();
        self.pickup_toast = None;
        self.pickup_fx.clear();
        self.hero_x = W * 0.5;
        self.hero_y = 148.0;
        self.boss = None;
        self.combo = 0;
        self.combo_t = 0.0;

        if let Some(name) = scene.strip_prefix("formation-") {
            self.formation = match name {
                "pincer" => Formation::Pincer,
                "escort" => Formation::Escort,
                "swarm" => Formation::Swarm,
                _ => Formation::Vee,
            };
            self.wave = match self.formation {
                Formation::Pincer => 2,
                Formation::Escort => 3,
                Formation::Swarm => 4,
                Formation::Vee => 1,
            };
            self.wave_spawned = 0;
            for _ in 0..4 {
                self.spawn_wave_slot();
                let i = self.aliens.len() - 1;
                self.aliens[i].y = 42.0 + (i % 2) as f32 * 34.0;
            }
            self.wave_banner_t = 999.0;
            return;
        }

        let phase = if scene == "boss2" { 2 } else { 1 };
        self.wave = 5;
        let (hp, max_hp) = if phase == 2 { (8, 20) } else { (20, 20) };
        self.boss = Some(Boss {
            x: W * 0.5,
            y: 60.0,
            vx: 55.0,
            hp,
            max_hp,
            fire_t: 999.0,
            hit_t: 0.0,
            phase,
        });
        self.wave_spawned = WAVE_QUOTA;
        self.wave_banner_t = 999.0;
        let bx = W * 0.5;
        let by = 60.0 + 26.0;
        if phase == 2 {
            self.boss_phase_t = 999.0;
            self.flash_t = FLASH_TIME;
            self.flash_red = true;
            self.burst_sparks(bx, 60.0, 18, Color::new(1.0, 0.4, 0.12, 1.0));
            for (dx, vx) in [(-24.0, -95.0), (-12.0, -48.0), (0.0, 0.0), (12.0, 48.0), (24.0, 95.0)] {
                self.alien_bolts.push(AlienBolt { x: bx + dx, y: by, vx });
            }
        } else {
            for dx in [-16.0, 0.0, 16.0] {
                self.alien_bolts.push(AlienBolt { x: bx + dx, y: by, vx: 0.0 });
            }
        }
    }

    /// Debug/demo layout used by `--demo` for a deterministic screenshot.
    pub(crate) fn demo_playfield(&mut self) {
        self.start();
        self.hero_x = 55.0;
        self.hero_y = 140.0;
        self.shields = 3;
        self.spawn_t = 9999.0;
        self.demo_mode = true;
        self.demo_t = 0.0;
        self.demo_wave = false;
        self.aliens = vec![
            demo_alien(AlienKind::Scout, 55.0, 45.0),
            demo_alien(AlienKind::Raider, 160.0, 45.0),
            {
                let mut b = demo_alien(AlienKind::Bomber, 265.0, 45.0);
                b.hp = 1;
                b
            },
            demo_alien(AlienKind::Grunt, 160.0, 88.0),
        ];
        self.powerups = vec![
            PowerUp {
                kind: PowerUpKind::Shield,
                x: 55.0,
                y: 130.0,
                t: 0.0,
            },
            PowerUp {
                kind: PowerUpKind::Rapid,
                x: 105.0,
                y: 130.0,
                t: 0.0,
            },
            PowerUp {
                kind: PowerUpKind::Bomb,
                x: 265.0,
                y: 130.0,
                t: 0.0,
            },
        ];
    }

    /// Map a physical/logical touch position into the 320x200 virtual screen.
    fn touch_virtual(p: Vec2) -> Option<Vec2> {
        let sw = screen_width();
        let sh = screen_height();
        let s = (sw / W).min(sh / H).floor().max(1.0);
        let vw = W * s;
        let vh = H * s;
        let ox = ((sw - vw) * 0.5).floor();
        let oy = ((sh - vh) * 0.5).floor();
        if p.x < ox || p.y < oy || p.x >= ox + vw || p.y >= oy + vh {
            return None;
        }
        Some(vec2((p.x - ox) / s, (p.y - oy) / s))
    }

    /// Touch-first screens: tap advances the intro, starts at the title,
    /// returns from scores, and treats the lower-right title prompt as the
    /// high-score button. Name entry uses the in-game touch keyboard on Android.
    fn touch_tap(&mut self, p: Vec2) {
        // A touch can synthesize a mouse click on Android; debounce the pair.
        let now = macroquad::time::get_time();
        if let Some((t, prev)) = self.last_tap_event {
            if now - t < 0.15 && (p - prev).length() < 6.0 {
                return;
            }
        }
        self.last_tap_event = Some((now, p));
        match self.state {
            State::Intro => {
                self.intro_t = 0.0;
                self.intro_page += 1;
                if self.intro_page > 1 {
                    self.state = State::Title;
                }
            }
            State::Title => {
                if p.y > 170.0 && p.x > W * 0.5 {
                    self.state = State::Scores;
                } else {
                    self.start();
                }
            }
            State::Scores => self.state = State::Title,
            State::Entry => {
                if !self.touch_keyboard {
                    self.touch_keyboard = true;
                } else {
                    self.entry_touch(p);
                }
            }
            State::Play => {}
        }
    }

    fn entry_touch(&mut self, p: Vec2) {
        for row in 0..4 {
            for col in 0..10 {
                let label = ENTRY_KEYS[row][col];
                if label.is_empty() {
                    continue;
                }
                let (x, y, w, h) = entry_key_rect(row, col);
                if p.x < x || p.y < y || p.x >= x + w || p.y >= y + h {
                    continue;
                }
                match label {
                    "SPC" => {
                        if self.entry_text.len() < HS_NAME_MAX {
                            self.entry_text.push(' ');
                        }
                    }
                    "DEL" => {
                        self.entry_text.pop();
                    }
                    "OK" => self.commit_entry(),
                    other => {
                        if self.entry_text.len() < HS_NAME_MAX {
                            if let Some(ch) = other.chars().next() {
                                self.entry_text.push(ch);
                            }
                        }
                    }
                }
                return;
            }
        }
    }

    fn commit_entry(&mut self) {
        self.highscores[self.entry_slot].name = self.entry_text.clone();
        save_scores(&self.highscores);
        self.touch_keyboard = false;
        self.state = State::Title;
    }

    pub(crate) fn enable_touch_keyboard(&mut self) {
        self.touch_keyboard = true;
    }

    fn update_touch(&mut self) {
        let touches = touches();
        self.touch_fire = false;
        if touches.is_empty() {
            self.touch_last = None;
            return;
        }
        for t in touches {
            let Some(p) = Self::touch_virtual(t.position) else { continue; };
            match t.phase {
                TouchPhase::Started => {
                    self.touch_last = Some(p);
                    self.touch_tap(p);
                    if self.state == State::Play {
                        self.touch_fire = true;
                    }
                }
                TouchPhase::Moved | TouchPhase::Stationary => {
                    if let Some(prev) = self.touch_last {
                        if self.state == State::Play && self.dying <= 0.0 {
                            self.hero_x = (self.hero_x + p.x - prev.x).clamp(17.0, W - 17.0);
                            self.hero_y = (self.hero_y + p.y - prev.y).clamp(17.0, 154.0);
                        }
                    }
                    self.touch_last = Some(p);
                }
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    self.touch_last = None;
                }
            }
        }
    }

    pub(crate) fn update(&mut self, dt: f32, audio: &mut Audio) {
        self.update_touch();
        // Android emulators (and some devices) deliver taps as mouse events.
        // Route them through the same screen tap path as touch.
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            if let Some(p) = Self::touch_virtual(vec2(mx, my)) {
                self.touch_tap(p);
            }
        }
        self.blink_t += dt;
        if self.blink_t >= GUN_BLINK {
            self.blink_t = 0.0;
            self.blink = !self.blink;
        }
        match self.state {
            State::Intro => {
                self.intro_t += dt;
                let skip = is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter);
                if skip || self.intro_t >= INTRO_PAGE_TIME {
                    self.intro_t = 0.0;
                    self.intro_page += 1;
                    if self.intro_page > 1 {
                        self.state = State::Title;
                    }
                }
            }
            State::Title => {
                if is_key_pressed(KeyCode::Space)
                    || is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::K)
                {
                    self.start();
                } else if is_key_pressed(KeyCode::H) {
                    self.state = State::Scores;
                }
            }
            State::Scores => {
                if get_last_key_pressed().is_some() {
                    self.state = State::Title;
                }
            }
            State::Entry => {
                if is_key_pressed(KeyCode::Enter) {
                    self.commit_entry();
                } else {
                    while let Some(ch) = get_char_pressed() {
                        if (ch.is_ascii_graphic() || ch == ' ')
                            && self.entry_text.len() < HS_NAME_MAX
                        {
                            self.entry_text.push(ch);
                        }
                    }
                    if is_key_pressed(KeyCode::Backspace) {
                        self.entry_text.pop();
                    }
                }
            }
            State::Play => self.update_play(dt, audio),
        }
        self.touch_fire = false;
    }

    fn burst_sparks(&mut self, x: f32, y: f32, count: usize, color: Color) {
        for _ in 0..count {
            let vx = self.rand_range(-70.0, 70.0);
            let vy = self.rand_range(-80.0, 20.0);
            self.sparks.push(Spark {
                x,
                y,
                vx,
                vy,
                t: 0.0,
                color,
            });
        }
        if self.sparks.len() > 64 {
            let cut = self.sparks.len() - 64;
            self.sparks.drain(0..cut);
        }
    }

    fn check_boss_phase(&mut self) {
        let mut became = false;
        if let Some(boss) = &mut self.boss {
            if boss.hp > 0 && boss.phase == 1 && boss.hp * 2 <= boss.max_hp {
                boss.phase = 2;
                became = true;
            }
        }
        if became {
            if let Some(boss) = self.boss {
                self.boss_phase_t = 1.4;
                self.flash_t = FLASH_TIME;
                self.flash_red = true;
                self.hitstop = 0.1;
                self.burst_sparks(boss.x, boss.y, 16, Color::new(1.0, 0.35, 0.12, 1.0));
            }
        }
    }

    fn fire_boss_volley(&mut self, phase: u8, bx: f32, by: f32) {
        if phase >= 2 {
            for (dx, vx) in [(-24.0, -95.0), (-12.0, -48.0), (0.0, 0.0), (12.0, 48.0), (24.0, 95.0)] {
                self.alien_bolts.push(AlienBolt { x: bx + dx, y: by + 26.0, vx });
            }
        } else {
            for dx in [-16.0, 0.0, 16.0] {
                self.alien_bolts.push(AlienBolt { x: bx + dx, y: by + 26.0, vx: 0.0 });
            }
        }
    }

    fn step_sparks(&mut self, dt: f32) {
        for spark in &mut self.sparks {
            spark.t += dt;
            spark.x += spark.vx * dt;
            spark.y += spark.vy * dt;
            spark.vy += 140.0 * dt;
        }
        self.sparks.retain(|spark| spark.t < 0.35);
    }

    fn tick_flash(&mut self, dt: f32) {
        self.flash_t = (self.flash_t - dt).max(0.0);
        self.boss_phase_t = (self.boss_phase_t - dt).max(0.0);
    }

    fn tick_powerup_timers(&mut self, dt: f32) {
        self.rapid_t = (self.rapid_t - dt).max(0.0);
        self.shield_t = (self.shield_t - dt).max(0.0);
        self.bomb_t = (self.bomb_t - dt).max(0.0);
    }

    fn update_play(&mut self, dt: f32, audio: &mut Audio) {
        if self.dying > 0.0 {
            self.dying -= dt;
            self.step_background(dt);
            self.step_booms(dt);
            if self.dying <= 0.0 {
                if self.qualifies() {
                    self.begin_entry();
                } else {
                    self.state = State::Title;
                }
            }
            return;
        }

        if self.hitstop > 0.0 {
            self.hitstop = (self.hitstop - dt).max(0.0);
            self.step_sparks(dt);
            self.step_booms(dt);
            self.tick_flash(dt);
            return;
        }

        self.tick_powerup_timers(dt);
        self.fire_cd = (self.fire_cd - dt).max(0.0);
        self.wave_banner_t = (self.wave_banner_t - dt).max(0.0);
        self.tick_flash(dt);
        if self.combo_t > 0.0 {
            self.combo_t -= dt;
            if self.combo_t <= 0.0 {
                self.combo = 0;
            }
        }

        if self.demo_mode && !self.planet_demo {
            self.demo_t += dt;
            let target = if self.demo_t < 0.8 {
                55.0
            } else if self.demo_t < 1.8 {
                105.0
            } else if self.demo_t < 3.0 {
                160.0
            } else {
                265.0
            };
            let step = HERO_SPEED * dt;
            self.hero_x += (target - self.hero_x).clamp(-step, step);
            self.hero_y = 140.0;
            if !self.demo_wave && self.demo_t > 3.0 {
                self.demo_wave = true;
                self.aliens = vec![
                    demo_alien(AlienKind::Scout, 55.0, 45.0),
                    demo_alien(AlienKind::Raider, 160.0, 45.0),
                    demo_alien(AlienKind::Bomber, 265.0, 45.0),
                    demo_alien(AlienKind::Grunt, 160.0, 88.0),
                ];
            }
        }

        let mut boss_shot = None;
        if let Some(boss) = &mut self.boss {
            boss.hit_t = (boss.hit_t - dt).max(0.0);
            let enraged = boss.phase >= 2;
            let speed = if enraged { 1.8 } else { 1.0 };
            boss.x += boss.vx * speed * dt;
            if boss.x < 48.0 {
                boss.x = 48.0;
                boss.vx = boss.vx.abs();
            } else if boss.x > W - 48.0 {
                boss.x = W - 48.0;
                boss.vx = -boss.vx.abs();
            }
            boss.fire_t -= dt;
            if boss.fire_t <= 0.0 && !self.demo_mode {
                boss.fire_t = if enraged { 0.82 } else { 1.35 };
                boss_shot = Some((boss.x, boss.y, boss.phase));
            }
        }
        if let Some((bx, by, phase)) = boss_shot {
            self.fire_boss_volley(phase, bx, by);
        }

        // Hero input.
        let mut dx = 0.0;
        let mut dy = 0.0;
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            dx -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            dx += 1.0;
        }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            dy -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            dy += 1.0;
        }
        self.hero_x = (self.hero_x + dx * HERO_SPEED * dt).clamp(17.0, W - 17.0);
        self.hero_y = (self.hero_y + dy * HERO_SPEED * dt).clamp(17.0, 154.0);

        let demo_fire = self.demo_mode && self.demo_t >= 2.0 && self.demo_t < 3.0;
        let pressed = is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::LeftControl)
            || is_key_pressed(KeyCode::LeftAlt)
            || is_mouse_button_pressed(MouseButton::Left)
            || self.touch_fire;
        let held = is_key_down(KeyCode::Space)
            || is_key_down(KeyCode::LeftControl)
            || is_key_down(KeyCode::LeftAlt)
            || is_mouse_button_down(MouseButton::Left)
            || self.touch_last.is_some()
            || demo_fire;
        let fire = fire_requested(pressed, held, self.rapid_t > 0.0, self.fire_cd);
        if fire {
            self.hero_bolts.push(HeroBolt {
                x: self.hero_x - 12.0,
                y: self.hero_y - 4.0,
            });
            self.hero_bolts.push(HeroBolt {
                x: self.hero_x + 11.0,
                y: self.hero_y - 4.0,
            });
            if self.rapid_t > 0.0 {
                self.fire_cd = RAPID_COOLDOWN;
            }
            audio.laser();
        }

        self.step_background(dt);

        // Hero bolts.
        for b in &mut self.hero_bolts {
            b.y -= HERO_BOLT_SPEED * dt;
        }
        self.hero_bolts.retain(|b| b.y > -16.0);

        // Alien spawns, matching the original 40..80 frame cadence. A wave
        // releases WAVE_QUOTA aliens; the next begins only after the field is
        // clear. Every fifth wave is a boss encounter.
        self.spawn_t -= dt;
        if !self.demo_mode
            && self.boss.is_none()
            && self.wave_spawned < WAVE_QUOTA
            && self.spawn_t <= 0.0
            && self.aliens.len() < 4
        {
            let free = 4 - self.aliens.len();
            let remaining = (WAVE_QUOTA - self.wave_spawned) as usize;
            let group = free.min(remaining).min(2);
            for _ in 0..group {
                self.spawn_wave_slot();
            }
            self.spawn_t = self.rand_range(1.1, 1.8);
        }

        // Aliens. Index loops: rand_range needs &mut self, so the RNG calls
        // must not sit inside a live borrow of self.aliens.
        for i in 0..self.aliens.len() {
            self.aliens[i].hit_t = (self.aliens[i].hit_t - dt).max(0.0);
            if self.demo_mode {
                continue;
            }
            let drift_speed = self.aliens[i].kind.drift();
            if self.aliens[i].drift_t <= dt {
                let vx = self.rand_range(-1.0, 1.0) * drift_speed;
                let t = self.rand_range(0.6, 2.0);
                let a = &mut self.aliens[i];
                a.vx = vx;
                a.drift_t = t;
            } else {
                self.aliens[i].drift_t -= dt;
            }
            let fall = self.aliens[i].kind.fall();
            let a = &mut self.aliens[i];
            a.x = (a.x + a.vx * dt).clamp(16.0, W - 16.0);
            a.y += fall * dt;
            if a.y > PLAY_H + 16.0 {
                a.y = -16.0;
            }
            a.fire_t -= dt;
        }
        // Fire from aliens (separate pass: needs the RNG and hero position).
        let hero_x = self.hero_x;
        let mut new_bolts = Vec::new();
        for i in 0..self.aliens.len() {
            let a = self.aliens[i];
            if a.fire_t <= 0.0 && a.y > -8.0 && a.y < PLAY_H {
                let near = (a.x - hero_x).abs() < 20.0;
                let chance = a.kind.fire_chance(near);
                let roll = self.rand();
                self.aliens[i].fire_t = a.kind.fire_lock();
                if roll < chance {
                    new_bolts.push(AlienBolt {
                        x: a.x - 11.0,
                        y: a.y + 3.0,
                        vx: 0.0,
                    });
                    new_bolts.push(AlienBolt {
                        x: a.x + 10.0,
                        y: a.y + 3.0,
                        vx: 0.0,
                    });
                }
            }
        }
        let fired = !new_bolts.is_empty();
        self.alien_bolts.extend(new_bolts);
        if fired {
            // Alien fire uses the same laser sample in the 1994 game.
            audio.laser();
        }

        for b in &mut self.alien_bolts {
            b.x += b.vx * dt;
            b.y += ALIEN_BOLT_SPEED * dt;
        }
        self.alien_bolts
            .retain(|b| b.y < PLAY_H + 16.0 && b.x > -16.0 && b.x < W + 16.0);

        // Collisions. The original used bitmap masks; here sprite radii, which
        // is the same hit feel at 32x31 sprites and cheaper on mobile.
        // hero bolts vs aliens
        let mut bolt_used = vec![false; self.hero_bolts.len()];
        let mut dead_aliens = Vec::new();
        for ai in 0..self.aliens.len() {
            if self.aliens[ai].hp <= 0 {
                dead_aliens.push(ai);
                continue;
            }
            for bi in 0..self.hero_bolts.len() {
                if bolt_used[bi] {
                    continue;
                }
                let a = self.aliens[ai];
                let b = self.hero_bolts[bi];
                if (a.x - b.x).abs() < 16.0 && (a.y - b.y).abs() < 15.0 {
                    bolt_used[bi] = true;
                    self.aliens[ai].hp -= 1;
                    if self.aliens[ai].hp <= 0 {
                        dead_aliens.push(ai);
                    } else {
                        self.aliens[ai].hit_t = 0.12;
                        self.burst_sparks(b.x, b.y, 3, Color::new(1.0, 0.8, 0.25, 1.0));
                        self.hitstop = 0.018;
                    }
                    break;
                }
            }
        }
        let mut boss_dead = false;
        let mut boss_hits: Vec<(f32, f32)> = Vec::new();
        if let Some(boss) = &mut self.boss {
            for (bi, bolt) in self.hero_bolts.iter().enumerate() {
                if bolt_used[bi] {
                    continue;
                }
                if (boss.x - bolt.x).abs() < 32.0 && (boss.y - bolt.y).abs() < 30.0 {
                    bolt_used[bi] = true;
                    boss.hp -= 1;
                    boss.hit_t = 0.12;
                    boss_hits.push((bolt.x, bolt.y));
                    if boss.hp <= 0 {
                        boss_dead = true;
                    }
                    break;
                }
            }
        }
        for (hx, hy) in boss_hits {
            self.burst_sparks(hx, hy, 3, Color::new(1.0, 0.65, 0.2, 1.0));
            self.hitstop = 0.018;
        }
        self.check_boss_phase();
        self.hero_bolts = self
            .hero_bolts
            .iter()
            .enumerate()
            .filter_map(|(i, b)| if bolt_used[i] { None } else { Some(*b) })
            .collect();
        dead_aliens.sort_unstable();
        dead_aliens.dedup();
        for &ai in dead_aliens.iter().rev() {
            let a = self.aliens.swap_remove(ai);
            self.explode(a.x, a.y);
            self.burst_sparks(a.x, a.y, 7, Color::new(1.0, 0.55, 0.15, 1.0));
            self.hitstop = 0.025;
            self.award_kill(a.kind.points());
            self.maybe_drop(a.kind, a.x, a.y);
            audio.explode();
        }
        if boss_dead {
            if let Some(boss) = self.boss.take() {
                self.explode(boss.x, boss.y);
                self.burst_sparks(boss.x, boss.y, 24, Color::new(1.0, 0.8, 0.25, 1.0));
                self.flash_t = 0.16;
                self.flash_red = true;
                self.hitstop = 0.12;
                self.award_kill(500);
                audio.explode();
            }
        }

        // alien bolts vs hero
        let mut hit = false;
        self.alien_bolts.retain(|b| {
            // The hero is 32x31; the old 9px half-width missed the ±10/11
            // alien bolts even when they crossed the wings.
            let d = (b.x - self.hero_x).abs() < 16.0 && (b.y - self.hero_y).abs() < 15.0;
            if d {
                hit = true;
            }
            !d
        });
        if hit {
            self.flash_t = 0.10;
            self.flash_red = true;
            self.hitstop = 0.03;
            self.combo = 0;
            self.combo_t = 0.0;
            self.shields -= 1;
            if self.shields <= 0 {
                self.shields = 0;
                self.dying = DEATH_DELAY;
                self.explode(self.hero_x, self.hero_y);
                audio.explode();
            }
        }

        // hero vs alien body
        let mut rammed = None;
        for (i, a) in self.aliens.iter().enumerate() {
            if (a.x - self.hero_x).abs() < 18.0 && (a.y - self.hero_y).abs() < 16.0 {
                rammed = Some(i);
                break;
            }
        }
        if let Some(i) = rammed {
            let a = self.aliens.swap_remove(i);
            self.explode(a.x, a.y);
            self.explode(self.hero_x, self.hero_y);
            self.shields = 0;
            self.dying = DEATH_DELAY;
            self.combo = 0;
            self.combo_t = 0.0;
            audio.explode();
        }
        let boss_ram = self.boss.map_or(false, |b| {
            (b.x - self.hero_x).abs() < 32.0 && (b.y - self.hero_y).abs() < 30.0
        });
        if boss_ram {
            if let Some(b) = self.boss.take() {
                self.explode(b.x, b.y);
            }
            self.explode(self.hero_x, self.hero_y);
            self.shields = 0;
            self.dying = DEATH_DELAY;
            self.combo = 0;
            self.combo_t = 0.0;
            audio.explode();
        }

        // Powerups fall and are collected by contact. The demo holds them in
        // place so the scripted hero path can show all three pickups.
        for p in &mut self.powerups {
            if !self.demo_mode {
                p.y += POWERUP_FALL * dt;
            }
            p.t += dt;
        }
        let mut picked = None;
        for (i, p) in self.powerups.iter().enumerate() {
            if (p.x - self.hero_x).abs() < 16.0 && (p.y - self.hero_y).abs() < 15.0 {
                picked = Some(i);
                break;
            }
        }
        if let Some(i) = picked {
            let p = self.powerups.swap_remove(i);
            self.pickup_fx.push(PickupFx {
                kind: p.kind,
                x: p.x,
                y: p.y,
                t: 0.0,
            });
            self.pickup_toast = Some(PickupToast { kind: p.kind, t: 0.0 });
            let burst = self.apply_powerup(p.kind);
            audio.pickup();
            if burst {
                audio.explode();
            }
        }
        self.powerups.retain(|p| p.y < PLAY_H + 8.0);

        if !self.demo_mode
            && self.boss.is_none()
            && self.wave_spawned >= WAVE_QUOTA
            && self.aliens.is_empty()
        {
            self.advance_wave();
        }

        self.step_booms(dt);
    }

    fn step_background(&mut self, dt: f32) {
        self.scroll = (self.scroll + SCROLL_SPEED * dt) % (TILE * MAP_ROWS as f32);
        let mut rng = self.rng;
        for p in &mut self.planets {
            p.y += p.vy * dt;
            let limit = PLAY_H + 32.0 * p.scale;
            if p.y > limit {
                rng = mix64(rng);
                p.y = -32.0 * p.scale;
                p.x = 16.0 + ((rng >> 40) as f32 / (1u64 << 24) as f32) * (W - 32.0);
            }
        }
        self.rng = rng;
    }

    fn step_booms(&mut self, dt: f32) {
        for b in &mut self.booms {
            b.t += dt;
        }
        self.booms
            .retain(|b| ((b.t / EXPLOSION_FRAME_TIME) as usize) < 5);
        for f in &mut self.pickup_fx {
            f.t += dt;
        }
        self.pickup_fx.retain(|f| f.t < 0.45);
        if let Some(t) = &mut self.pickup_toast {
            t.t += dt;
        }
        if self.pickup_toast.map_or(false, |t| t.t > 1.5) {
            self.pickup_toast = None;
        }
    }

    pub(crate) fn draw(&self, gfx: &Gfx) {
        draw_rectangle(0.0, 0.0, W, H, BLACK);
        match self.state {
            State::Intro => self.draw_intro(gfx),
            State::Title => {
                draw_texture(&gfx.title, 0.0, 0.0, WHITE);
                self.panel_lines_pad(gfx, &["Space: To Play    H: For High Scores"], INTRO_COLOR, 176.0, 3.0);
            }
            State::Play => {
                self.draw_starfield(gfx);
                self.draw_planets(gfx);
                self.draw_play(gfx);
                self.draw_hud(gfx);
            }
            State::Scores => self.draw_high_scores(gfx, false),
            State::Entry => {
                if self.touch_keyboard {
                    self.draw_touch_entry(gfx);
                } else {
                    self.draw_high_scores(gfx, true);
                }
            }
        }
    }

    /// One hard 8x8 glyph from the bitmap atlas; no anti-aliasing.
    fn glyph(&self, gfx: &Gfx, ch: char, x: f32, y: f32, _color: Color) {
        let code = ch as usize;
        if code >= 128 {
            return;
        }
        let gx = ((code % 16) * 8) as f32;
        let gy = ((code / 16) * 8) as f32;
        // Original intent: a +2/+2 black copy of the glyph, then the gold
        // vertical gradient on top. No all-around outline.
        draw_texture_ex(
            &gfx.font,
            x + 2.0,
            y + 2.0,
            Color::new(0.0, 0.0, 0.0, 1.0),
            DrawTextureParams {
                dest_size: Some(vec2(8.0, 8.0)),
                source: Some(Rect::new(gx, gy, 8.0, 8.0)),
                ..Default::default()
            },
        );
        // Rows sampled from the title lettering: orange edge, bright gold
        // centre, orange lower edge.
        let gold = [
            (252, 140, 0),
            (252, 196, 0),
            (252, 220, 0),
            (252, 252, 0),
            (252, 252, 0),
            (252, 220, 0),
            (252, 180, 0),
            (252, 140, 0),
        ];
        for (row, (r, g, b)) in gold.iter().enumerate() {
            for dx in [0.0, 1.0] {
                draw_texture_ex(
                    &gfx.font,
                    x + dx,
                    y + row as f32,
                    Color::new(*r as f32 / 255.0, *g as f32 / 255.0, *b as f32 / 255.0, 1.0),
                    DrawTextureParams {
                        dest_size: Some(vec2(8.0, 1.0)),
                        source: Some(Rect::new(gx, gy + row as f32, 8.0, 1.0)),
                        ..Default::default()
                    },
                );
            }
        }
    }

    fn text8(&self, gfx: &Gfx, text: &str, x: f32, y: f32, color: Color) {
        for (i, ch) in text.chars().enumerate() {
            self.glyph(gfx, ch, x + 8.0 * i as f32, y, color);
        }
    }

    fn text8_center(&self, gfx: &Gfx, text: &str, y: f32, color: Color) {
        let cells = text.chars().count() as f32;
        let x = ((W - cells * 8.0) * 0.5).floor();
        self.text8(gfx, text, x, y, color);
    }

    /// The title-art box: a bright 236 outer rim, a directional middle ring
    /// (top 184, left 200, bottom/right 184), an inner bevel lit top-left
    /// (168) and dark bottom-right (132), filled rounded corners with no
    /// background showing through, and a hard black +2/+3 shadow.
    fn panel(&self, gfx: &Gfx, x: f32, y: f32, w: f32, h: f32) {
        let x = x.round() as i32;
        let y = y.round() as i32;
        let w = w.round() as i32;
        let h = h.round() as i32;
        if w < 12 || h < 12 {
            return;
        }
        let r = 3;
        // True black, single direction, rounded to the panel shape.
        fill_round(x + 2, y + 3, w, h, r, Color::new(0.0, 0.0, 0.0, 1.0));
        // Red dither fills the whole inner square; the rounded border pass
        // then covers every corner wedge, so no black gaps remain.
        // Random field from the blank patch's own palette; no tile seams.
        draw_texture_ex(
            &gfx.panel_noise,
            (x + 3) as f32,
            (y + 3) as f32,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2((w - 6) as f32, (h - 6) as f32)),
                source: Some(Rect::new(0.0, 0.0, (w - 6) as f32, (h - 6) as f32)),
                ..Default::default()
            },
        );
        let g = |v: u8| Color::new(v as f32 / 255.0, v as f32 / 255.0, v as f32 / 255.0, 1.0);
        for py in y..y + h {
            for px in x..x + w {
                let Some(ring) = panel_ring(px, py, x, y, w, h, r) else {
                    continue;
                };
                let color = match ring {
                    0 => {
                        let (top, left, bottom, right) = (g(236), g(236), g(236), g(216));
                        edge_color(px, py, x, y, w, h, top, left, bottom, right)
                    }
                    1 => {
                        let (top, left, bottom, right) = (g(184), g(200), g(184), g(168));
                        edge_color(px, py, x + 1, y + 1, w - 2, h - 2, top, left, bottom, right)
                    }
                    2 => {
                        let (top, left, bottom, right) = (g(168), g(168), g(132), g(132));
                        edge_color(px, py, x + 2, y + 2, w - 4, h - 4, top, left, bottom, right)
                    }
                    _ => continue,
                };
                draw_rectangle(px as f32, py as f32, 1.0, 1.0, color);
            }
        }
        // Corner dither sampled from the PCX: small dark/medium pixels at
        // the extreme diagonal, not a large smooth arc.
        let dith = [
            (x + 1, y + 1, 100),
            (x + 2, y + 1, 152),
            (x + 1, y + 2, 152),
            (x + w - 2, y + 1, 100),
            (x + w - 3, y + 1, 152),
            (x + w - 2, y + 2, 152),
            (x + w - 2, y + h - 2, 60),
            (x + w - 3, y + h - 2, 116),
            (x + w - 2, y + h - 3, 116),
            (x + 1, y + h - 2, 60),
            (x + 2, y + h - 2, 116),
            (x + 1, y + h - 3, 116),
        ];
        for (px, py, v) in dith {
            draw_rectangle(px as f32, py as f32, 1.0, 1.0, g(v));
        }
    }

    /// Panel sized to its text, centred at `top`, with balanced padding.
    fn panel_lines_pad(
        &self,
        gfx: &Gfx,
        lines: &[&str],
        color: Color,
        top: f32,
        pad: f32,
    ) {
        let max_cells = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as f32;
        let content_w = max_cells * 8.0 + 2.0 * pad;
        let content_h = lines.len() as f32 * 10.0 - 2.0 + 2.0 * pad;
        let w = content_w + 6.0;
        let h = content_h + 6.0;
        let x = ((W - w) * 0.5).floor();
        self.panel(gfx, x, top, w, h);
        for (i, line) in lines.iter().enumerate() {
            let line_cells = line.chars().count() as f32;
            self.text8(
                gfx,
                line,
                x + 3.0 + pad + ((content_w - 2.0 * pad - line_cells * 8.0) * 0.5).floor(),
                top + 3.0 + pad + 10.0 * i as f32,
                color,
            );
        }
    }

    fn panel_lines(&self, gfx: &Gfx, lines: &[&str], color: Color, top: f32) {
        self.panel_lines_pad(gfx, lines, color, top, 8.0);
    }

    fn draw_intro(&self, gfx: &Gfx) {
        if self.intro_page == 0 {
            self.panel_lines(
                gfx,
                &["Coriolis Group Books", "Presents"],
                INTRO_COLOR,
                56.0,
            );
        } else {
            self.panel_lines(
                gfx,
                &["A", "Dave Roberts", "Production"],
                INTRO_COLOR,
                48.0,
            );
        }
    }

    fn draw_touch_entry(&self, gfx: &Gfx) {
        self.panel(gfx, 8.0, 8.0, 304.0, 184.0);
        self.text8_center(gfx, "NEW HIGH SCORE", 16.0, HS_COLOR);
        let score = format!("SCORE {}", self.score);
        self.text8_center(gfx, &score, 28.0, HS_COLOR);

        draw_rectangle(40.0, 38.0, 240.0, 14.0, Color::new(0.0, 0.0, 0.0, 1.0));
        draw_rectangle_lines(40.0, 38.0, 240.0, 14.0, 1.0, Color::new(0.86, 0.86, 0.86, 1.0));
        let cursor = if (get_time() * 2.0) as i64 % 2 == 0 { "_" } else { " " };
        let name = format!("{}{}", self.entry_text, cursor);
        let cells = name.chars().count() as f32;
        self.text8(gfx, &name, ((W - cells * 8.0) * 0.5).floor(), 41.0, HS_COLOR);

        for row in 0..4 {
            for col in 0..10 {
                let label = ENTRY_KEYS[row][col];
                if label.is_empty() {
                    continue;
                }
                let (x, y, w, h) = entry_key_rect(row, col);
                draw_rectangle(x, y, w, h, Color::new(0.10, 0.10, 0.13, 1.0));
                draw_rectangle_lines(x, y, w, h, 1.0, Color::new(0.86, 0.86, 0.86, 1.0));
                let cells = label.chars().count() as f32;
                self.text8(gfx, label, x + ((w - cells * 8.0) * 0.5).floor(), y + 5.0, HS_COLOR);
            }
        }
        self.text8_center(gfx, "Tap letters, then OK", 164.0, HS_COLOR);
    }

    fn draw_high_scores(&self, gfx: &Gfx, entry: bool) {
        self.panel(gfx, 21.0, 5.0, 270.0, 144.0);
        self.text8_center(gfx, "*** High Scores ***", 16.0, INTRO_COLOR);
        for i in 0..HS_LEN {
            let name = if entry && i == self.entry_slot {
                let cursor = if (get_time() * 2.0) as i64 % 2 == 0 { "_" } else { " " };
                format!("{}{}", self.entry_text, cursor)
            } else {
                self.highscores[i].name.clone()
            };
            let name: String = name.chars().take(HS_NAME_MAX).collect();
            let y = 40.0 + 10.0 * i as f32;
            // The original 8x8 text grid: rank at column 4, name at column 8,
            // five score cells ending at column 35.
            let rank = format!("{:2}.", i + 1);
            self.text8(gfx, &rank, 32.0, y, HS_COLOR);
            self.text8(gfx, &name, 64.0, y, HS_COLOR);
            let score = format!("{}", self.highscores[i].score);
            let x = 240.0 + (5usize.saturating_sub(score.len())) as f32 * 8.0;
            self.text8(gfx, &score, x, y, HS_COLOR);
        }
        if entry {
            self.panel_lines_pad(gfx, &["TYPE NAME - ENTER TO SAVE"], ENTRY_COLOR, 168.0, 6.0);
        } else {
            self.panel_lines_pad(gfx, &["Press Any Key"], HS_COLOR, 168.0, 6.0);
        }
    }

    fn draw_starfield(&self, gfx: &Gfx) {
        let base = (self.scroll / TILE).floor() as i64;
        let off = self.scroll - base as f32 * TILE;
        for row in -1..=(PLAY_H / TILE).ceil() as i64 {
            for col in 0..COLS {
                let mi = (base + row).rem_euclid(MAP_ROWS as i64) as usize;
                let cell = self.map[mi * COLS + col];
                let t = if cell == 1 { &gfx.stars[1] } else { &gfx.stars[0] };
                let y = row as f32 * TILE + off;
                if y > -TILE && y < PLAY_H {
                    draw_texture(t, col as f32 * TILE, y, WHITE);
                }
            }
        }
    }

    fn draw_planets(&self, gfx: &Gfx) {
        for p in &self.planets {
            let size = 32.0 * p.scale;
            draw_texture_ex(
                &gfx.earth,
                p.x - size * 0.5,
                p.y - size * 0.5,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(size, size)),
                    ..Default::default()
                },
            );
        }
    }

    fn draw_play(&self, gfx: &Gfx) {
        let hero_tex = &gfx.hero[self.blink as usize];
        // Missiles and trails.
        for b in &self.hero_bolts {
            draw_texture_centered(&gfx.trail_up, b.x, b.y + 4.0, WHITE);
            draw_texture_centered(&gfx.missile, b.x, b.y, WHITE);
        }
        for b in &self.alien_bolts {
            draw_texture_centered(&gfx.trail_dn, b.x, b.y - 4.0, WHITE);
            draw_texture_centered(&gfx.missile, b.x, b.y, WHITE);
        }
        for a in &self.aliens {
            let tex = &gfx.alien[a.kind as usize][self.blink as usize];
            let tint = if a.hit_t > 0.0 {
                Color::new(1.0, 0.3, 0.18, 1.0)
            } else {
                WHITE
            };
            draw_texture_centered(tex, a.x, a.y, tint);
            if a.hp < a.kind.hp() {
                let x = a.x - 4.0;
                let y = a.y - 19.0;
                draw_rectangle(x - 1.0, y - 1.0, 10.0, 4.0, BLACK);
                for i in 0..a.kind.hp() {
                    let color = if i < a.hp {
                        Color::new(1.0, 0.55, 0.12, 1.0)
                    } else {
                        Color::new(0.24, 0.16, 0.08, 1.0)
                    };
                    draw_rectangle(x + i as f32 * 4.0, y, 3.0, 2.0, color);
                }
                // Persistent damage scar: a hot ember on the wounded side.
                draw_rectangle(a.x + 5.0, a.y + 7.0, 2.0, 2.0, Color::new(1.0, 0.4, 0.08, 1.0));
            }
        }
        if let Some(boss) = &self.boss {
            let tex = &gfx.boss[self.blink as usize];
            let tint = if boss.hit_t > 0.0 {
                Color::new(1.0, 0.3, 0.18, 1.0)
            } else if boss.phase >= 2 {
                Color::new(1.0, 0.72, 0.62, 1.0)
            } else {
                WHITE
            };
            draw_texture_ex(
                tex,
                boss.x - 32.0,
                boss.y - 31.0,
                tint,
                DrawTextureParams {
                    dest_size: Some(vec2(64.0, 62.0)),
                    ..Default::default()
                },
            );
        }
        for p in &self.powerups {
            let frame = ((p.t * 12.0) as usize) % 4;
            draw_texture_centered(&gfx.powerup[p.kind as usize][frame], p.x, p.y, WHITE);
        }
        if self.dying <= 0.0 {
            draw_texture_centered(hero_tex, self.hero_x, self.hero_y, WHITE);
        }
        for b in &self.booms {
            let frame = ((b.t / EXPLOSION_FRAME_TIME) as usize).min(4);
            draw_texture_centered(&gfx.boom[frame], b.x, b.y, WHITE);
        }
        for spark in &self.sparks {
            let alpha = (1.0 - spark.t / 0.35).clamp(0.0, 1.0);
            draw_rectangle(
                spark.x,
                spark.y,
                1.0,
                1.0,
                Color::new(spark.color.r, spark.color.g, spark.color.b, alpha),
            );
        }
        self.draw_pickup_feedback(gfx);
        self.draw_overlays(gfx);
        if self.flash_t > 0.0 {
            let alpha = (self.flash_t / FLASH_TIME).clamp(0.0, 1.0) * FLASH_ALPHA;
            let c = if self.flash_red {
                Color::new(1.0, 0.16, 0.08, alpha)
            } else {
                Color::new(1.0, 1.0, 1.0, alpha)
            };
            draw_rectangle(0.0, 0.0, W, H, c);
        }
    }

    fn draw_overlays(&self, gfx: &Gfx) {
        if let Some(boss) = &self.boss {
            let w = 200.0;
            let x = (W - w) * 0.5;
            let y = 2.0;
            draw_rectangle(x - 1.0, y - 1.0, w + 2.0, 7.0, BLACK);
            draw_rectangle(x, y, w, 5.0, Color::new(0.25, 0.04, 0.04, 1.0));
            let frac = (boss.hp as f32 / boss.max_hp.max(1) as f32).clamp(0.0, 1.0);
            let bar = if boss.phase >= 2 {
                Color::new(1.0, 0.55, 0.08, 1.0)
            } else {
                Color::new(1.0, 0.32, 0.12, 1.0)
            };
            draw_rectangle(x, y, w * frac, 5.0, bar);
            if self.boss_phase_t > 0.0 {
                self.text8_center(gfx, "ENRAGED", ENRAGED_Y, Color::new(1.0, 0.55, 0.08, 1.0));
            }
        }

        if self.combo >= 2 {
            let label = format!("x{}", self.combo.clamp(2, 5));
            let w = label.chars().count() as f32 * 8.0 + 8.0;
            let x = 4.0;
            let y = 3.0;
            draw_rectangle(x, y, w, 13.0, Color::new(0.02, 0.02, 0.04, 0.82));
            draw_rectangle_lines(x, y, w, 13.0, 1.0, Color::new(1.0, 0.78, 0.18, 1.0));
            self.text8(gfx, &label, x + 4.0, y + 3.0, WHITE);
            let frac = (self.combo_t / 3.5).clamp(0.0, 1.0);
            draw_rectangle(x, y + 12.0, w * frac, 1.0, Color::new(1.0, 0.55, 0.1, 1.0));
        }

        if self.wave_banner_t > 0.0 {
            let text = if self.boss.is_some() {
                "BOSS WAVE".to_string()
            } else {
                format!("WAVE {} {}", self.wave, self.formation.label())
            };
            let w = text.chars().count() as f32 * 8.0 + 22.0;
            let x = ((W - w) * 0.5).floor();
            let y = if self.boss.is_some() { 100.0 } else { WAVE_BANNER_Y };
            draw_rectangle(x, y, w, 15.0, Color::new(0.02, 0.02, 0.04, 0.78));
            draw_rectangle_lines(x, y, w, 15.0, 1.0, Color::new(1.0, 0.78, 0.18, 1.0));
            self.text8(gfx, &text, x + 11.0, y + 4.0, WHITE);
        }
    }

    fn pickup_color(kind: PowerUpKind) -> Color {
        match kind {
            PowerUpKind::Shield => Color::new(0.35, 0.95, 1.0, 1.0),
            PowerUpKind::Rapid => Color::new(1.0, 0.78, 0.18, 1.0),
            PowerUpKind::Bomb => Color::new(1.0, 0.32, 0.20, 1.0),
        }
    }

    fn pickup_label(kind: PowerUpKind) -> &'static str {
        match kind {
            PowerUpKind::Shield => "SHIELD +1",
            PowerUpKind::Rapid => "RAPID FIRE",
            PowerUpKind::Bomb => "SUPER BOMB",
        }
    }

    fn draw_pickup_feedback(&self, gfx: &Gfx) {
        for f in &self.pickup_fx {
            let p = (f.t / 0.45).clamp(0.0, 1.0);
            let color = Self::pickup_color(f.kind);
            let alpha = 1.0 - p;
            let radius = 4.0 + p * 26.0;
            draw_circle_lines(
                f.x,
                f.y,
                radius,
                1.0,
                Color::new(color.r, color.g, color.b, alpha),
            );
            for k in 0..4 {
                let a = std::f32::consts::FRAC_PI_2 * k as f32 + p;
                let sx = f.x + a.cos() * (radius + 3.0);
                let sy = f.y + a.sin() * (radius + 3.0);
                draw_rectangle(sx, sy, 2.0, 2.0, Color::new(1.0, 1.0, 0.9, alpha));
            }
        }
        if let Some(toast) = &self.pickup_toast {
            let label = Self::pickup_label(toast.kind);
            let color = Self::pickup_color(toast.kind);
            let w = label.chars().count() as f32 * 8.0 + 30.0;
            let x = ((W - w) * 0.5).floor();
            let y = if self.boss.is_some() { 10.0 } else { 6.0 };
            draw_rectangle(
                x,
                y,
                w,
                15.0,
                Color::new(0.02, 0.02, 0.04, 0.82),
            );
            draw_rectangle_lines(x, y, w, 15.0, 1.0, color);
            let frame = ((toast.t * 12.0) as usize) % 4;
            draw_texture_ex(
                &gfx.powerup[toast.kind as usize][frame],
                x + 4.0,
                y + 2.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(11.0, 11.0)),
                    ..Default::default()
                },
            );
            self.text8(gfx, label, x + 20.0, y + 4.0, color);
        }
    }

    fn draw_hud(&self, gfx: &Gfx) {
        let hud_tex = &gfx.hud[self.blink as usize];
        draw_texture(hud_tex, 0.0, PLAY_H, WHITE);

        // Shield bar: measured from the 1994 build at x=96..136, y=180..190.
        // Palette entry 47 (163,255,0) is the live bar; entry 173 (255,19,0)
        // is the remainder. A full bar covers all five segments with no dividers.
        let bar_x = 96.0;
        let bar_y = 180.0;
        let bar_w = 40.0;
        let bar_h = 10.0;
        draw_rectangle(bar_x, bar_y, bar_w, bar_h, Color::new(1.0, 19.0 / 255.0, 0.0, 1.0));
        if self.shields > 0 {
            let filled = bar_w * (self.shields as f32 / 5.0);
            draw_rectangle(bar_x, bar_y, filled, bar_h, Color::new(163.0 / 255.0, 1.0, 0.0, 1.0));
        }

        // Six score digits at (237,182): SCORE_NUMBERS_LEFT/TOP in ALIEN3.C,
        // measured at the same place in the original DOS frame.
        let digits = 6;
        let start_x = 237.0;
        let score = self.score.min(999999);
        for i in 0..digits {
            let div = 10u32.pow((digits - 1 - i) as u32);
            let d = (score / div) % 10;
            draw_texture(&gfx.digit[d as usize], start_x + i as f32 * 8.0, 182.0, WHITE);
        }

        // Active powerup indicators in the top-right column: rapid fire,
        // shield and super-bomb charge. Each is a 20x20 capsule with a 2 px
        // drain bar underneath (rows at y=4, 30 and 56).
        let slots = [
            (
                PowerUpKind::Rapid,
                self.rapid_t,
                RAPID_TIME,
                Color::new(1.0, 0.75, 0.1, 1.0),
            ),
            (
                PowerUpKind::Shield,
                self.shield_t,
                SHIELD_TIME,
                Self::pickup_color(PowerUpKind::Shield),
            ),
            (
                PowerUpKind::Bomb,
                self.bomb_t,
                BOMB_TIME,
                Self::pickup_color(PowerUpKind::Bomb),
            ),
        ];
        let frame = ((get_time() * 10.0) as usize) % 4;
        for (slot, (kind, t, duration, color)) in slots.iter().enumerate() {
            if *t <= 0.0 {
                continue;
            }
            let x = W - 24.0;
            let y = 4.0 + slot as f32 * 26.0;
            draw_texture_ex(
                &gfx.powerup[*kind as usize][frame],
                x,
                y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(20.0, 20.0)),
                    ..Default::default()
                },
            );
            let frac = (*t / *duration).clamp(0.0, 1.0);
            draw_rectangle(x, y + 22.0, 20.0 * frac, 2.0, *color);
        }
    }
}

fn inside_round(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32, r: i32) -> bool {
    let fx = px as f32 + 0.5;
    let fy = py as f32 + 0.5;
    let x0 = x as f32;
    let y0 = y as f32;
    let x1 = (x + w - 1) as f32;
    let y1 = (y + h - 1) as f32;
    let r = r as f32;
    let qx = fx.clamp(x0 + r, x1 - r);
    let qy = fy.clamp(y0 + r, y1 - r);
    (fx - qx).powi(2) + (fy - qy).powi(2) <= r * r
}

fn panel_ring(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32, r: i32) -> Option<i32> {
    if !inside_round(px, py, x, y, w, h, r) {
        return None;
    }
    for i in 1..=3 {
        if !inside_round(px, py, x + i, y + i, w - 2 * i, h - 2 * i, (r - i).max(0)) {
            return Some(i - 1);
        }
    }
    Some(3)
}

fn edge_color(
    px: i32,
    py: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    top: Color,
    left: Color,
    bottom: Color,
    right: Color,
) -> Color {
    let dt = py - y;
    let dl = px - x;
    let db = (y + h - 1) - py;
    let dr = (x + w - 1) - px;
    let m = dt.min(dl).min(db).min(dr);
    if m == dt {
        top
    } else if m == dl {
        left
    } else if m == db {
        bottom
    } else {
        right
    }
}

fn fill_round(x: i32, y: i32, w: i32, h: i32, r: i32, color: Color) {
    for py in y..y + h {
        let mut first = None;
        let mut last = 0;
        for px in x..x + w {
            if inside_round(px, py, x, y, w, h, r) {
                if first.is_none() {
                    first = Some(px);
                }
                last = px;
            }
        }
        if let Some(f) = first {
            draw_rectangle(f as f32, py as f32, (last - f + 1) as f32, 1.0, color);
        }
    }
}

fn draw_texture_centered(t: &Texture2D, x: f32, y: f32, color: Color) {
    draw_texture(t, x - t.width() / 2.0, y - t.height() / 2.0, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn powerups_apply_effects() {
        let mut g = Game::new(1);
        g.start();
        g.shields = 2;
        g.apply_powerup(PowerUpKind::Shield);
        assert_eq!(g.shields, 3);
        assert_eq!(g.shield_t, SHIELD_TIME);

        g.rapid_t = 0.0;
        g.apply_powerup(PowerUpKind::Rapid);
        assert!(g.rapid_t > 0.0);

        g.aliens.clear();
        g.score = 0;
        g.aliens.push(Alien {
            kind: AlienKind::Scout,
            hp: 1,
            hit_t: 0.0,
            x: 10.0,
            y: 10.0,
            vx: 0.0,
            drift_t: 1.0,
            fire_t: 1.0,
        });
        let burst = g.apply_powerup(PowerUpKind::Bomb);
        assert!(burst);
        assert!(g.aliens.is_empty());
        assert_eq!(g.score, 15);
        assert_eq!(g.bomb_t, BOMB_TIME);
    }

    #[test]
    fn powerup_hud_timers_decay_and_reset() {
        let mut g = Game::new(1);
        g.start();
        assert_eq!(g.shield_t, 0.0);
        assert_eq!(g.bomb_t, 0.0);
        g.apply_powerup(PowerUpKind::Shield);
        g.apply_powerup(PowerUpKind::Bomb);
        g.tick_powerup_timers(0.5);
        assert!((g.shield_t - (SHIELD_TIME - 0.5)).abs() < 1e-6);
        assert!((g.bomb_t - (BOMB_TIME - 0.5)).abs() < 1e-6);
        g.tick_powerup_timers(10.0);
        assert_eq!(g.shield_t, 0.0);
        assert_eq!(g.bomb_t, 0.0);
        g.apply_powerup(PowerUpKind::Shield);
        g.apply_powerup(PowerUpKind::Bomb);
        g.start();
        assert_eq!(g.shield_t, 0.0);
        assert_eq!(g.bomb_t, 0.0);
    }

    #[test]
    fn planets_respawn_only_offscreen() {
        let mut g = Game::new(1);
        g.start();
        assert!(g.map.iter().all(|&c| c <= 1));
        let limit = PLAY_H + 32.0 * g.planets[0].scale + 1.0;
        g.planets[0].y = limit;
        g.step_background(0.01);
        assert!(g.planets[0].y < 0.0);
        assert!((16.0..=W - 16.0).contains(&g.planets[0].x));
    }

    #[test]
    fn waves_spawn_boss_and_combo_multiplies() {
        let mut g = Game::new(1);
        g.start();
        g.wave = 4;
        g.advance_wave();
        assert_eq!(g.wave, 5);
        assert!(g.boss.is_some());
        assert!(g.wave_banner_t > 0.0);
        assert_eq!(g.wave_spawned, WAVE_QUOTA);

        g.combo = 0;
        g.score = 0;
        g.award_kill(10);
        assert_eq!(g.combo, 1);
        assert_eq!(g.score, 10);
        g.award_kill(10);
        assert_eq!(g.combo, 2);
        assert_eq!(g.score, 30);
    }

    #[test]
    fn rapid_fire_accepts_tap_or_hold() {
        // Regression: a fresh tap must fire even while the auto-fire cooldown runs.
        assert!(fire_requested(true, false, true, 0.05));
        assert!(fire_requested(true, false, false, 0.0));
        assert!(fire_requested(false, true, true, 0.0));
        assert!(!fire_requested(false, true, true, 0.02));
        assert!(!fire_requested(false, false, true, 0.0));
    }

    #[test]
    fn every_formation_spawns_in_bounds() {
        let mut g = Game::new(1);
        g.start();
        for formation in [Formation::Vee, Formation::Pincer, Formation::Escort, Formation::Swarm] {
            g.formation = formation;
            g.aliens.clear();
            g.wave_spawned = 0;
            for _ in 0..4 {
                g.spawn_wave_slot();
            }
            assert_eq!(g.aliens.len(), 4, "{formation:?}");
            for a in &g.aliens {
                assert!((16.0..=W - 16.0).contains(&a.x), "{formation:?} x={}", a.x);
                assert!(a.y < 0.0, "{formation:?} y={}", a.y);
                assert_eq!(a.hp, a.kind.hp());
            }
        }

        g.formation = Formation::Pincer;
        g.aliens.clear();
        g.wave_spawned = 0;
        for _ in 0..4 {
            g.spawn_wave_slot();
        }
        assert_eq!(g.aliens[0].kind, AlienKind::Raider);
        assert_eq!(g.aliens[1].kind, AlienKind::Scout);
        assert!(g.aliens[0].x < 64.0 && g.aliens[1].x > W - 64.0);

        g.formation = Formation::Escort;
        g.aliens.clear();
        g.wave_spawned = 0;
        g.spawn_wave_slot();
        assert_eq!(g.aliens[0].kind, AlienKind::Bomber);
    }

    #[test]
    fn boss_phase_and_volley_regressions() {
        let mut g = Game::new(1);
        g.start();
        g.spawn_boss();
        let max = g.boss.unwrap().max_hp;
        if let Some(boss) = &mut g.boss {
            boss.hp = max / 2 + 1;
        }
        g.check_boss_phase();
        assert_eq!(g.boss.unwrap().phase, 1);
        if let Some(boss) = &mut g.boss {
            boss.hp = max / 2;
        }
        g.flash_t = 0.0;
        g.sparks.clear();
        g.hitstop = 0.0;
        g.check_boss_phase();
        assert_eq!(g.boss.unwrap().phase, 2);
        assert!(g.flash_t > 0.0);
        assert!(g.hitstop > 0.0);
        assert!(g.sparks.len() >= 16);

        g.alien_bolts.clear();
        g.fire_boss_volley(1, 160.0, 60.0);
        assert_eq!(g.alien_bolts.len(), 3);
        assert!(g.alien_bolts.iter().all(|b| b.vx == 0.0));

        g.alien_bolts.clear();
        g.fire_boss_volley(2, 160.0, 60.0);
        assert_eq!(g.alien_bolts.len(), 5);
        assert!(g.alien_bolts.iter().any(|b| b.vx < 0.0));
        assert!(g.alien_bolts.iter().any(|b| b.vx > 0.0));
    }

    #[test]
    fn wave_advance_schedules_boss_every_five() {
        let mut g = Game::new(1);
        g.start();
        g.wave = 4;
        g.advance_wave();
        assert_eq!(g.wave, 5);
        assert!(g.boss.is_some());
        assert_eq!(g.wave_spawned, WAVE_QUOTA);
        assert!(g.wave_banner_t > 0.0);
    }

    #[test]
    fn powerup_caps_and_juice_cleanup() {
        let mut g = Game::new(1);
        g.start();
        g.shields = 5;
        g.apply_powerup(PowerUpKind::Shield);
        assert_eq!(g.shields, 5);

        g.aliens.clear();
        g.aliens.push(demo_alien(AlienKind::Grunt, 100.0, 100.0));
        g.flash_t = 0.0;
        g.hitstop = 0.0;
        assert!(g.apply_powerup(PowerUpKind::Bomb));
        assert!(g.aliens.is_empty());
        assert!(g.flash_t > 0.0);
        assert!(g.hitstop > 0.0);

        g.sparks.clear();
        g.burst_sparks(100.0, 100.0, 5, Color::new(1.0, 1.0, 1.0, 1.0));
        assert_eq!(g.sparks.len(), 5);
        g.step_sparks(0.4);
        assert!(g.sparks.is_empty());
    }

    #[test]
    fn map_contains_only_stars() {
        let mut g = Game::new(7);
        g.start();
        assert!(g.map.iter().all(|cell| *cell <= 1));
    }

    #[test]
    fn high_score_file_round_trip() {
        let dir = std::env::temp_dir().join(format!("aa-hs-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("AAHSCORE.DAT");

        let mut scores = default_scores();
        scores[0].name = "KEVIN".to_string();
        scores[0].score = 120;
        save_scores_to(&path, &scores);
        let loaded = load_scores_from(&path);

        assert_eq!(loaded.len(), HS_LEN);
        assert_eq!(loaded[0].name, "KEVIN");
        assert_eq!(loaded[0].score, 120);
        assert_eq!(loaded[9].score, 10);

        std::fs::remove_dir_all(&dir).ok();
    }
}
