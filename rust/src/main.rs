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
//! `--seed N`, `--window WxH`. They exist so the build can be smoke-tested and
//! screenshotted without a human at the keyboard.
//!
//! ## Screen-door grid (branch feature)
//! `--grid` enables a post-processing pass (`grid.rs`): the game is drawn into
//! a 320x200 render target and scaled through a shader with integer pitch
//! geometry — `k = s - gutter` content pixels, square, plus a whole-pixel black
//! gutter. RGB needs `k >= 3`, so s >= 4; `--grid` alone defaults the window to
//! 1280x800 (3 px content + 1 px gutter). `G` toggles it live; `[` / `]` change
//! the gutter. `--grid-mode hard|soft`, `--grid-gap`, `--grid-gain` and
//! `--no-subpixel` set the initial treatment.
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
mod grid;

use assets::{Audio, Gfx, Track};
use game::{Game, State, H, W};
use grid::{Grid, Mode};

const VERSION: &str = env!("CARGO_PKG_VERSION");

struct Opts {
    frames: u64,
    shot: Option<String>,
    state: State,
    audio: bool,
    seed: u64,
    grid: bool,
    grid_mode: Mode,
    grid_gap: f32,
    grid_gain: Option<f32>,
    subpixel: bool,
    novsync: bool,
}

fn parse_opts() -> Opts {
    let mut o = Opts {
        frames: u64::MAX,
        shot: None,
        state: State::Title,
        audio: true,
        seed: 0x5eed_1994,
        grid: false,
        grid_mode: Mode::Hard,
        grid_gap: 1.0,
        grid_gain: None,
        subpixel: true,
        novsync: false,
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
            "--grid" => {
                o.grid = true;
                i += 1;
            }
            "--grid-gap" if i + 1 < args.len() => {
                o.grid_gap = args[i + 1].parse().unwrap_or(o.grid_gap);
                i += 2;
            }
            "--grid-mode" if i + 1 < args.len() => {
                o.grid_mode = match args[i + 1].as_str() {
                    "soft" => Mode::Soft,
                    _ => Mode::Hard,
                };
                i += 2;
            }
            "--grid-gain" if i + 1 < args.len() => {
                if let Ok(v) = args[i + 1].parse::<f32>() {
                    o.grid_gain = Some(v);
                }
                i += 2;
            }
            "--novsync" => {
                o.novsync = true;
                i += 1;
            }
            "--no-subpixel" => {
                o.subpixel = false;
                i += 1;
            }
            "--window" if i + 1 < args.len() => {
                // Consumed by window_conf(); accepted here so the parser does
                // not warn about it.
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
    // `--window 1280x800` sets an exact integer scale (4x at 1280x800).
    let args: Vec<String> = env::args().collect();
    // The RGB grid needs s >= 4 (3 content px + 1 gutter). Default to 4x when
    // the grid is requested and no explicit window was given.
    let want_grid = args.iter().any(|a| a == "--grid");
    let has_window = args.iter().any(|a| a == "--window");
    let mut width = if want_grid && !has_window { 1280 } else { 960 };
    let mut height = if want_grid && !has_window { 800 } else { 600 };
    if let Some(pos) = args.iter().position(|a| a == "--window") {
        if let Some(v) = args.get(pos + 1) {
            if let Some((w, h)) = v.split_once('x') {
                if let (Ok(w), Ok(h)) = (w.parse::<i32>(), h.parse::<i32>()) {
                    if w >= 320 && h >= 200 {
                        width = w;
                        height = h;
                    }
                }
            }
        }
    }
    let novsync = args.iter().any(|a| a == "--novsync");
    Conf {
        platform: macroquad::miniquad::conf::Platform {
            swap_interval: if novsync { Some(0) } else { None },
            ..Default::default()
        },
        window_title: "Alien Alley (Rust)".to_owned(),
        window_width: width,
        window_height: height,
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
    let mut grid = Grid::new(
        opts.grid,
        opts.grid_mode,
        opts.grid_gap.round() as i32,
        opts.grid_gap,
        opts.grid_gain,
        opts.subpixel,
    );
    let game_rt = render_target(320, 200);
    game_rt.texture.set_filter(FilterMode::Nearest);
    if opts.state == State::Play {
        game.start();
    } else if opts.state == State::Over {
        game.start();
        game.state = State::Over;
    }
    eprintln!(
        "Alien Alley v{VERSION}: 320x200 native, assets embedded, \
         audio={} state={:?} grid={} mode={:?} gap={} subpixel={}",
        opts.audio, game.state, grid.enabled, grid.mode, opts.grid_gap, grid.subpixel
    );

    let bench_start = get_time();
    let mut frame: u64 = 0;
    loop {
        let dt = get_frame_time().min(0.05);

        if is_key_pressed(KeyCode::Escape) {
            std::process::exit(0);
        }
        if is_key_pressed(KeyCode::G) {
            grid.enabled = !grid.enabled;
            eprintln!("grid: {}", if grid.enabled { "on" } else { "off" });
        }
        if is_key_pressed(KeyCode::LeftBracket) {
            match grid.mode {
                Mode::Hard => grid.gap_hard = (grid.gap_hard - 1).clamp(1, 3),
                Mode::Soft => grid.gap_soft = (grid.gap_soft - 0.02).clamp(0.01, 0.45),
            }
            grid.rebuild();
            eprintln!("grid gap: {}", if grid.mode == Mode::Hard { grid.gap_hard as f32 } else { grid.gap_soft });
        }
        if is_key_pressed(KeyCode::RightBracket) {
            match grid.mode {
                Mode::Hard => grid.gap_hard = (grid.gap_hard + 1).clamp(1, 3),
                Mode::Soft => grid.gap_soft = (grid.gap_soft + 0.02).clamp(0.01, 0.45),
            }
            grid.rebuild();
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
        // Floor the letterbox offsets: a half-pixel origin would put texels on
        // fractional device pixels, which nearest sampling cannot align.
        let ox = ((sw - vw) * 0.5).floor();
        let oy = ((sh - vh) * 0.5).floor();
        // 1) Draw the game into a native 320x200 render target. The camera
        //    maps the virtual screen exactly; render-target y is already
        //    flipped, so zoom.y is negative here (unlike the screen camera).
        set_camera(&Camera2D {
            target: vec2(W / 2.0, H / 2.0),
            zoom: vec2(2.0 / W, -2.0 / H),
            render_target: Some(game_rt.clone()),
            ..Default::default()
        });
        clear_background(Color::new(0.02, 0.02, 0.03, 1.0));
        game.draw(&gfx);

        // 2) Blit the target to the window, optionally through the grid shader.
        set_default_camera();
        clear_background(Color::new(0.02, 0.02, 0.03, 1.0));
        grid.draw(&game_rt.texture, ox, oy, vw, vh);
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
            if opts.frames != u64::MAX {
                let elapsed = get_time() - bench_start;
                eprintln!(
                    "{} frames in {:.3}s = {:.1} fps",
                    frame + 1,
                    elapsed,
                    (frame + 1) as f64 / elapsed
                );
            }
            break;
        }
        next_frame().await;
        frame += 1;
    }
}
