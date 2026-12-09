//! Alien Alley — the desktop entry point.
//!
//! This file owns everything that needs a window: command-line flags, the
//! camera used for integer-scaled 320x200 presentation, screen-space overlays,
//! and the frame loop. The game rules live in `game.rs`; the embedded assets
//! and audio mixer live in `assets.rs`.
//!
//! ## Presentation
//! The canvas is always 320x200 world units. Each frame computes an integer
//! scale that fits the window, sets a `Camera2D` that maps exactly that area,
//! and draws. Fractional scales are avoided on purpose: every VGA pixel stays a
//! square block rather than a blurred rectangle.
//!
//! ## Command-line flags
//! `--frames N`, `--shot PATH`, `--state title|play|over`, `--no-audio`,
//! `--seed N`. They exist so the build can be smoke-tested and screenshotted
//! without a human at the keyboard.
//!
//! ## Portability
//! Nothing here is Windows-specific. macroquad/miniquad runs on Windows,
//! Linux, macOS, wasm and Android; the assets are embedded in the binary, so
//! an Android packaging step only needs the same crate and an NDK toolchain.
//! Input already accepts keyboard, WASD and mouse; gamepad support would be
//! added in `game.rs` without touching presentation.

use macroquad::prelude::*;
use std::env;

mod assets;
mod game;

use assets::{Audio, Gfx, Track};
use game::{Game, State, H, W};

const VERSION: &str = env!("CARGO_PKG_VERSION");

struct Opts {
    frames: u64,
    shot: Option<String>,
    state: State,
    audio: bool,
    seed: u64,
}

fn parse_opts() -> Opts {
    let mut o = Opts {
        frames: u64::MAX,
        shot: None,
        state: State::Title,
        audio: true,
        seed: 0x5eed_1994,
    };
    let args: Vec<String> = env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--frames" if i + 1 < args.len() => {
                o.frames = args[i + 1].parse().unwrap_or(u64::MAX);
                i += 2;
            }
            "--shot" if i + 1 < args.len() => {
                o.shot = Some(args[i + 1].clone());
                i += 2;
            }
            "--state" if i + 1 < args.len() => {
                o.state = match args[i + 1].as_str() {
                    "play" => State::Play,
                    "over" => State::Over,
                    _ => State::Title,
                };
                i += 2;
            }
            "--no-audio" => {
                o.audio = false;
                i += 1;
            }
            "--seed" if i + 1 < args.len() => {
                o.seed = args[i + 1].parse().unwrap_or(o.seed);
                i += 2;
            }
            other => {
                eprintln!("unknown argument: {other}");
                i += 1;
            }
        }
    }
    o
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Alien Alley (Rust)".to_owned(),
        window_width: 960,
        window_height: 600,
        high_dpi: false,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let opts = parse_opts();
    let gfx = Gfx::load();
    let mut audio = Audio::load(opts.audio).await;
    let mut game = Game::new(opts.seed);
    if opts.state == State::Play {
        game.start();
    } else if opts.state == State::Over {
        game.start();
        game.state = State::Over;
    }
    eprintln!(
        "Alien Alley v{VERSION}: 320x200 native, assets embedded, \
         audio={} state={:?}",
        opts.audio, game.state
    );

    let mut frame: u64 = 0;
    loop {
        let dt = get_frame_time().min(0.05);

        if is_key_pressed(KeyCode::Escape) {
            std::process::exit(0);
        }

        game.update(dt, &mut audio);
        match game.state {
            State::Title => audio.music(Track::Intro),
            State::Play => audio.music(Track::Main),
            State::Over => audio.music(Track::End),
        }

        // Letterboxed, integer-scaled 320x200 presentation.
        let sw = screen_width();
        let sh = screen_height();
        let scale = (sw / W).min(sh / H).floor().max(1.0);
        let vw = W * scale;
        let vh = H * scale;
        let ox = (sw - vw) * 0.5;
        let oy = (sh - vh) * 0.5;
        clear_background(Color::new(0.02, 0.02, 0.03, 1.0));
        let cam = Camera2D {
            target: vec2(W / 2.0, H / 2.0),
            zoom: vec2(2.0 * scale / sw, 2.0 * scale / sh),
            ..Default::default()
        };
        set_camera(&cam);
        game.draw(&gfx);

        // Screen-space overlays (crisp default font).
        set_default_camera();
        let overlay = |text: &str, y: f32, size: u16, color: Color| {
            let m = measure_text(text, None, size, 1.0);
            draw_text(
                text,
                ox + (vw - m.width) * 0.5,
                oy + y,
                size as f32,
                color,
            );
        };

        let blink_on = ((get_time() * 2.0) as i64) % 2 == 0;
        match game.state {
            State::Title => {
                draw_rectangle(ox, oy + vh - 34.0, vw, 24.0, Color::new(0.0, 0.0, 0.0, 0.6));
                if blink_on {
                    overlay(
                        "PRESS SPACE TO PLAY",
                        vh - 16.0,
                        22,
                        Color::new(1.0, 0.85, 0.3, 1.0),
                    );
                }
            }
            State::Over => {
                overlay("GAME OVER", vh * 0.40, 34, Color::new(1.0, 0.35, 0.3, 1.0));
                overlay(
                    &format!("SCORE {}", game.score),
                    vh * 0.52,
                    24,
                    WHITE,
                );
                overlay(
                    &format!("BEST {}", game.best.max(game.score)),
                    vh * 0.60,
                    20,
                    Color::new(0.7, 0.9, 1.0, 1.0),
                );
                if blink_on {
                    overlay("SPACE: TITLE", vh * 0.72, 20, Color::new(1.0, 0.85, 0.3, 1.0));
                }
            }
            State::Play => {}
        }

        let ver = format!("v{VERSION}");
        let vm = measure_text(&ver, None, 16, 1.0);
        draw_text(
            &ver,
            sw - vm.width - 10.0,
            sh - 8.0,
            16.0,
            Color::new(0.75, 0.75, 0.8, 0.85),
        );

        if frame >= opts.frames {
            if let Some(path) = &opts.shot {
                get_screen_data().export_png(path);
                eprintln!("wrote {path}");
            }
            break;
        }
        next_frame().await;
        frame += 1;
    }
}
