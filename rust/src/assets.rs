//! Embedded art and audio.
//!
//! ## What lives here
//! The 1994 game shipped loose PCX, WAV and MIDI files next to the EXE. This
//! module does the modern equivalent: every file the game needs is embedded in
//! the executable at compile time with `include_bytes!`, decoded once at
//! startup, and handed to the rest of the program through plain structs.
//!
//! ## Why embed instead of load from disk
//! * One artifact to ship (and later one APK): nothing can go missing.
//! * No search path rules, no working-directory bugs, no "assets/ not found"
//!   when the binary is copied elsewhere.
//! * The compiler includes the bytes in the binary, so a truncated or deleted
//!   asset is a compile error, not a runtime crash.
//!
//! ## The asset contract
//! `assets/manifest.json` records where every PNG came from: PCX source file,
//! SHA-256, size and whether palette index 0 was turned into alpha (sprites)
//! or left opaque (title, HUD, digits). `tools/convert_assets.py` regenerates
//! the whole set; this module only names the files the game uses.
//!
//! ## Audio design
//! Music is Ogg Vorbis rendered from the original MIDI by
//! `tools/render_music.sh` (FluidSynth + FluidR3 GM, normalised). Sound effects
//! are the port's 11 kHz WAV files. `Track` models the three music states and
//! `Audio::music` switches tracks idempotently, so calling it every frame from
//! the main loop is free.

use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;

fn load_tex(bytes: &[u8]) -> Texture2D {
    let t = Texture2D::from_file_with_format(bytes, None);
    t.set_filter(FilterMode::Nearest);
    t
}

macro_rules! tex {
    ($rel:literal) => {
        load_tex(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), $rel)))
    };
}

pub(crate) struct Gfx {
    pub(crate) title: Texture2D,
    pub(crate) hud: [Texture2D; 2],
    pub(crate) hero: [Texture2D; 2],
    /// Four enemy classes, each with normal/blink frames.
    pub(crate) alien: [[Texture2D; 2]; 4],
    /// Command-ship boss frames (generated Elite art).
    pub(crate) boss: [Texture2D; 2],
    /// Shield, rapid-fire and super-bomb capsules, four animation frames each.
    pub(crate) powerup: [[Texture2D; 4]; 3],
    pub(crate) boom: [Texture2D; 5],
    pub(crate) missile: Texture2D,
    pub(crate) trail_up: Texture2D,
    pub(crate) trail_dn: Texture2D,
    pub(crate) stars: [Texture2D; 2],
    pub(crate) earth: Texture2D,
    pub(crate) digit: [Texture2D; 10],
    /// 8x8 OCR-A-style font approximated from the title art (no font file shipped).
    pub(crate) font: Texture2D,
    /// 320x160 random field sampled from the title PCX's blank red patch.
    pub(crate) panel_noise: Texture2D,
}

impl Gfx {
    pub(crate) fn load() -> Self {
        // 16x8 glyph atlas from the raw 128x8 font binary (bit 0 = left).
        let bytes = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/font/ocra8.bin"));
        let mut atlas = Image::gen_image_color(128, 64, Color::new(0.0, 0.0, 0.0, 0.0));
        for code in 0..128usize {
            for row in 0..8usize {
                let bits = bytes[code * 8 + row];
                for col in 0..8usize {
                    if bits & (1 << col) != 0 {
                        atlas.set_pixel(
                            ((code % 16) * 8 + col) as u32,
                            ((code / 16) * 8 + row) as u32,
                            WHITE,
                        );
                    }
                }
            }
        }
        let font = Texture2D::from_image(&atlas);
        font.set_filter(FilterMode::Nearest);

        // Random per-pixel field drawn from the exact 50x20 blank patch.
        let patch = Image::from_file_with_format(
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/gfx/qb64/panel-red.png")),
            Some(ImageFormat::Png),
        )
        .expect("panel-red.png");
        let mut noise = Image::gen_image_color(320, 160, BLACK);
        let mut seed = 0x5EED_1994u64;
        for y in 0..160u32 {
            for x in 0..320u32 {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                let sx = (seed % patch.width as u64) as u32;
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                let sy = (seed % patch.height as u64) as u32;
                noise.set_pixel(x, y, patch.get_pixel(sx, sy));
            }
        }
        let panel_noise = Texture2D::from_image(&noise);
        panel_noise.set_filter(FilterMode::Nearest);
        Self {
            title: tex!("/../assets/gfx/qb64/title.png"),
            hud: [
                tex!("/../assets/gfx/qb64/hud0.png"),
                tex!("/../assets/gfx/qb64/hud1.png"),
            ],
            hero: [
                tex!("/../assets/gfx/qb64/hero0.png"),
                tex!("/../assets/gfx/qb64/hero1.png"),
            ],
            alien: [
                [
                    tex!("/../assets/generated/enemies/grunt-0.png"),
                    tex!("/../assets/generated/enemies/grunt-1.png"),
                ],
                [
                    tex!("/../assets/generated/enemies/scout-0.png"),
                    tex!("/../assets/generated/enemies/scout-1.png"),
                ],
                [
                    tex!("/../assets/generated/enemies/raider-0.png"),
                    tex!("/../assets/generated/enemies/raider-1.png"),
                ],
                [
                    tex!("/../assets/generated/enemies/bomber-0.png"),
                    tex!("/../assets/generated/enemies/bomber-1.png"),
                ],
            ],
            boss: [
                tex!("/../assets/generated/enemies/elite-0.png"),
                tex!("/../assets/generated/enemies/elite-1.png"),
            ],
            powerup: [
                [
                    tex!("/../assets/generated/powerups/shield-0.png"),
                    tex!("/../assets/generated/powerups/shield-1.png"),
                    tex!("/../assets/generated/powerups/shield-2.png"),
                    tex!("/../assets/generated/powerups/shield-3.png"),
                ],
                [
                    tex!("/../assets/generated/powerups/rapid-0.png"),
                    tex!("/../assets/generated/powerups/rapid-1.png"),
                    tex!("/../assets/generated/powerups/rapid-2.png"),
                    tex!("/../assets/generated/powerups/rapid-3.png"),
                ],
                [
                    tex!("/../assets/generated/powerups/bomb-0.png"),
                    tex!("/../assets/generated/powerups/bomb-1.png"),
                    tex!("/../assets/generated/powerups/bomb-2.png"),
                    tex!("/../assets/generated/powerups/bomb-3.png"),
                ],
            ],
            boom: [
                tex!("/../assets/gfx/qb64/explosion0.png"),
                tex!("/../assets/gfx/qb64/explosion1.png"),
                tex!("/../assets/gfx/qb64/explosion2.png"),
                tex!("/../assets/gfx/qb64/explosion3.png"),
                tex!("/../assets/gfx/qb64/explosion4.png"),
            ],
            missile: tex!("/../assets/gfx/qb64/missile.png"),
            trail_up: tex!("/../assets/gfx/qb64/missiletrailup.png"),
            trail_dn: tex!("/../assets/gfx/qb64/missiletraildn.png"),
            stars: [
                tex!("/../assets/gfx/qb64/stars1.png"),
                tex!("/../assets/gfx/qb64/stars2.png"),
            ],
            earth: tex!("/../assets/gfx/qb64/earth.png"),
            digit: [
                tex!("/../assets/gfx/qb64/0.png"),
                tex!("/../assets/gfx/qb64/1.png"),
                tex!("/../assets/gfx/qb64/2.png"),
                tex!("/../assets/gfx/qb64/3.png"),
                tex!("/../assets/gfx/qb64/4.png"),
                tex!("/../assets/gfx/qb64/5.png"),
                tex!("/../assets/gfx/qb64/6.png"),
                tex!("/../assets/gfx/qb64/7.png"),
                tex!("/../assets/gfx/qb64/8.png"),
                tex!("/../assets/gfx/qb64/9.png"),
            ],
            font,
            panel_noise,
        }
    }
}

macro_rules! snd {
    ($rel:literal) => {
        load_sound_from_bytes(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), $rel)))
            .await
            .ok()
    };
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Track {
    None,
    Intro,
    Main,
    End,
}

pub(crate) struct Audio {
    laser: Option<Sound>,
    explode: Option<Sound>,
    pickup: Option<Sound>,
    intro: Option<Sound>,
    main: Option<Sound>,
    end: Option<Sound>,
    track: Track,
}

impl Audio {
    pub(crate) async fn load(enabled: bool) -> Self {
        if !enabled {
            return Self {
                laser: None,
                explode: None,
                pickup: None,
                intro: None,
                main: None,
                end: None,
                track: Track::None,
            };
        }
        let laser = snd!("/../assets/audio/sfx/laser.wav");
        let explode = snd!("/../assets/audio/sfx/explode.wav");
        let pickup = snd!("/../assets/audio/sfx/pickup.wav");
        let intro = snd!("/../assets/audio/music/alienintro.ogg");
        let main = snd!("/../assets/audio/music/alienmain.ogg");
        let end = snd!("/../assets/audio/music/alienend.ogg");
        if intro.is_none() || main.is_none() || end.is_none() {
            eprintln!("audio: one or more music tracks failed to load");
        }
        Self {
            laser,
            explode,
            pickup,
            intro,
            main,
            end,
            track: Track::None,
        }
    }

    pub(crate) fn music(&mut self, want: Track) {
        if self.track == want {
            return;
        }
        let old = match self.track {
            Track::Intro => self.intro.as_ref(),
            Track::Main => self.main.as_ref(),
            Track::End => self.end.as_ref(),
            Track::None => None,
        };
        if let Some(s) = old {
            stop_sound(s);
        }
        let new = match want {
            Track::Intro => self.intro.as_ref(),
            Track::Main => self.main.as_ref(),
            Track::End => self.end.as_ref(),
            Track::None => None,
        };
        if let Some(s) = new {
            play_sound(
                s,
                PlaySoundParams {
                    looped: true,
                    volume: 0.55,
                },
            );
        }
        self.track = want;
    }

    pub(crate) fn laser(&self) {
        if let Some(s) = &self.laser {
            play_sound(
                s,
                PlaySoundParams {
                    looped: false,
                    volume: 0.45,
                },
            );
        }
    }

    pub(crate) fn explode(&self) {
        if let Some(s) = &self.explode {
            play_sound(
                s,
                PlaySoundParams {
                    looped: false,
                    volume: 0.7,
                },
            );
        }
    }

    pub(crate) fn pickup(&self) {
        if let Some(s) = &self.pickup {
            play_sound(
                s,
                PlaySoundParams {
                    looped: false,
                    volume: 0.6,
                },
            );
        }
    }
}

