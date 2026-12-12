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
//! `--frames N`, `--shot PATH`, `--state intro|title|play|scores|entry`, `--no-audio`,
//! `--seed N`, `--window WxH`. They exist so the build can be smoke-tested and
//! screenshotted without a human at the keyboard.
//!
//! ## Screen-door grid
//! A post-processing pass (`grid.rs`) draws the game into a 320x200 render
//! target and scales it through a shader with integer pitch geometry —
//! `k = s - gutter` content pixels, square, plus a whole-pixel black gutter.
//! RGB needs `k >= 3`, so s >= 4. The grid is on by default at any window size
//! and low pitches use mono; `--no-grid` disables it. `G` toggles it live;
//! `[` / `]` change the gutter. `--grid-mode hard|soft`, `--grid-gap`, `--grid-gain` and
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
    grid_check: bool,
    shields: i32,
    touch_keys: bool,
    demo: bool,
    demo_overlays: bool,
    demo_planet: bool,
    demo_scene: Option<String>,
    record: Option<String>,
    record_fps: f32,
}

fn parse_opts() -> Opts {
    let mut o = Opts {
        frames: u64::MAX,
        shot: None,
        state: State::Title,
        audio: true,
        seed: 0x5eed_1994,
        grid: true,
        grid_mode: Mode::Hard,
        grid_gap: 1.0,
        grid_gain: None,
        subpixel: true,
        novsync: false,
        shields: 5,
        touch_keys: false,
        demo: false,
        demo_overlays: false,
        demo_planet: false,
        demo_scene: None,
        record: None,
        record_fps: 12.0,
        grid_check: false,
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
                    "intro" => State::Intro,
                    "scores" => State::Scores,
                    "entry" => State::Entry,
                    _ => State::Title,
                };
                i += 2;
            }
            "--shields" if i + 1 < args.len() => {
                o.shields = args[i + 1].parse().unwrap_or(5);
                i += 2;
            }
            "--touch-keys" => {
                o.touch_keys = true;
                i += 1;
            }
            "--demo" => {
                o.demo = true;
                i += 1;
            }
            "--demo-overlays" => {
                o.demo_overlays = true;
                i += 1;
            }
            "--demo-planet" => {
                o.demo_planet = true;
                i += 1;
            }
            "--demo-scene" if i + 1 < args.len() => {
                o.demo_scene = Some(args[i + 1].clone());
                i += 2;
            }
            "--record" if i + 1 < args.len() => {
                o.record = Some(args[i + 1].clone());
                i += 2;
            }
            "--record-fps" if i + 1 < args.len() => {
                o.record_fps = args[i + 1].parse::<f32>().unwrap_or(12.0).max(1.0);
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
            "--no-grid" => {
                o.grid = false;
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
            "--grid-check" => {
                o.grid_check = true;
                o.grid = true;
                o.state = State::Play;
                if o.frames == u64::MAX {
                    o.frames = 10;
                }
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


/// Measure the gutter lattice on a captured frame over the solid shield bar.
///
/// The bar is 40x10 native pixels of lime at (96,180); every physical pixel in
/// that area should be either content or a 1px gutter. We try every phase of
/// the lattice and report the closest match, so a single misplaced or skipped
/// line shows up as mismatches. Returns (mismatches, total, phase_x, phase_y).
fn check_grid_frame(img: &Image, ox: f32, oy: f32, scale: i32, gap: i32) -> (u64, u64, i32, i32) {
    let s = scale.max(2);
    let k = (s - gap).max(1);
    let x0 = (ox as i32 + 96 * s).max(0) as u32;
    let x1 = (ox as i32 + 136 * s).max(0) as u32;
    let y0 = (oy as i32 + 180 * s).max(0) as u32;
    let y1 = (oy as i32 + 190 * s).max(0) as u32;
    let mut best = (u64::MAX, 0u64, 0i32, 0i32);
    for py in 0..s {
        for px in 0..s {
            let mut mismatches = 0u64;
            let mut total = 0u64;
            for y in y0..y1.min(img.height as u32) {
                for x in x0..x1.min(img.width as u32) {
                    let gx = (x as i32 - ox as i32 - px).rem_euclid(s) >= k;
                    let gy = (y as i32 - oy as i32 - py).rem_euclid(s) >= k;
                    let expected_black = gx || gy;
                    // get_screen_data() stores rows bottom-up (export_png
                    // flips them); sample with a flipped y.
                    let sy = img.height as u32 - 1 - y;
                    let c = img.get_pixel(x, sy);
                    let black = c.r < 0.02 && c.g < 0.02 && c.b < 0.02;
                    if black != expected_black {
                        mismatches += 1;
                    }
                    total += 1;
                }
            }
            if mismatches < best.0 {
                best = (mismatches, total, px, py);
            }
        }
    }
    best
}

fn next_window_preset(current_width: f32) -> (f32, f32) {
    const PRESETS: [(f32, f32); 3] = [(960.0, 600.0), (1280.0, 800.0), (1600.0, 1000.0)];
    let nearest = PRESETS
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            (a.0 - current_width)
                .abs()
                .partial_cmp(&(b.0 - current_width).abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i)
        .unwrap_or(0);
    PRESETS[(nearest + 1) % PRESETS.len()]
}

fn window_conf() -> Conf {
    // `--window 1280x800` sets an exact integer scale (4x at 1280x800).
    let args: Vec<String> = env::args().collect();
    // The RGB grid needs s >= 4 (3 content px + 1 gutter). Default to 4x when
    // the grid is requested and no explicit window was given.
    let no_grid = args.iter().any(|a| a == "--no-grid");
    let has_window = args.iter().any(|a| a == "--window");
    let mut width = if !no_grid && !has_window { 1284 } else { 960 };
    let mut height = if !no_grid && !has_window { 804 } else { 600 };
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
        // Render into the real framebuffer. With high_dpi=false the OS
        // compositor upscales a low-resolution framebuffer on scaled displays,
        // which turns the 1 px gutters into fractional, uneven lines.
        high_dpi: true,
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
    match opts.state {
        State::Play => game.start(),
        State::Title => game.show_title(),
        State::Scores => game.show_scores(),
        State::Entry => game.demo_entry(),
        State::Intro => {}
    }
    game.set_shields(opts.shields);
    if opts.touch_keys {
        game.enable_touch_keyboard();
    }
    if opts.demo {
        game.demo_playfield();
    }
    if opts.demo_overlays {
        game.demo_overlays();
    }
    if opts.demo_planet {
        game.demo_planet();
    }
    if let Some(scene) = &opts.demo_scene {
        game.demo_scene(scene);
    }
    let (fb_w, fb_h) = macroquad::miniquad::window::screen_size();
    let dpi = macroquad::miniquad::window::dpi_scale();
    eprintln!(
        "Alien Alley v{VERSION}: framebuffer {:.0}x{:.0} @ {:.2} dpi, \
         audio={} state={:?} grid={} mode={:?} gap={} subpixel={}",
        fb_w, fb_h, dpi, opts.audio, game.state, grid.enabled, grid.mode,
        opts.grid_gap, grid.subpixel
    );

    // Never present the grid below an RGB-capable pitch: at 3x the content is
    // only 2x2 with a 1px gutter, which reads as a coarse dot matrix. Grow the
    // window once at startup so the 3x content keeps 1px gutters (4x pitch).
    if let Some(dir) = &opts.record {
        std::fs::create_dir_all(dir).expect("record directory");
    }
    let mut record_i: u32 = 0;
    let mut record_next: f64 = 0.0;
    let mut fullscreen = false;
    let bench_start = get_time();
    let mut frame: u64 = 0;
    loop {
        let dt = get_frame_time().min(0.05);

        if is_key_pressed(KeyCode::Escape) {
            game.persist();
            std::process::exit(0);
        }
        if is_key_pressed(KeyCode::F2) {
            if fullscreen {
                set_fullscreen(false);
                fullscreen = false;
            }
            let (w, h) = next_window_preset(screen_width());
            request_new_screen_size(w, h);
            eprintln!("window: {}x{}", w, h);
        }
        if is_key_pressed(KeyCode::F11) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
            eprintln!("fullscreen: {}", fullscreen);
        }
        // Grid shortcuts must not fire while a high-score name is being typed.
        let typing = game.state == State::Entry;
        if !typing && is_key_pressed(KeyCode::G) {
            grid.enabled = !grid.enabled;
            eprintln!("grid: {}", if grid.enabled { "on" } else { "off" });
        }
        if !typing && is_key_pressed(KeyCode::LeftBracket) {
            match grid.mode {
                Mode::Hard => grid.gap_hard = (grid.gap_hard - 1).clamp(1, 3),
                Mode::Soft => grid.gap_soft = (grid.gap_soft - 0.02).clamp(0.01, 0.45),
            }
            grid.rebuild();
            eprintln!("grid gap: {}", if grid.mode == Mode::Hard { grid.gap_hard as f32 } else { grid.gap_soft });
        }
        if !typing && is_key_pressed(KeyCode::RightBracket) {
            match grid.mode {
                Mode::Hard => grid.gap_hard = (grid.gap_hard + 1).clamp(1, 3),
                Mode::Soft => grid.gap_soft = (grid.gap_soft + 0.02).clamp(0.01, 0.45),
            }
            grid.rebuild();
        }

        game.update(dt, &mut audio);
        match game.state {
            State::Intro => audio.music(Track::None),
            State::Title => audio.music(Track::Intro),
            State::Play => audio.music(Track::Main),
            State::Scores | State::Entry => audio.music(Track::End),
        }

        // Letterboxed, integer-scaled 320x200 presentation, computed in
        // PHYSICAL framebuffer pixels. macroquad's screen_width()/height() are
        // logical (framebuffer / dpi); using them here would make the grid
        // pitch fractional on a 125%/150% display.
        let (fb_w, fb_h) = macroquad::miniquad::window::screen_size();
        let scale = (fb_w / W).min(fb_h / H).floor().max(1.0);
        let vw = W * scale;
        let vh = H * scale;
        // Integer origin in physical pixels. The blit camera below maps one
        // world unit to one physical pixel, so this is exact even when the
        // leftover margin is odd.
        let ox = ((fb_w - vw) * 0.5).floor();
        let oy = ((fb_h - vh) * 0.5).floor();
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
        //    A 1:1 physical-pixel camera (not the default logical one) puts the
        //    quad on exact integer device pixels.
        set_camera(&Camera2D {
            target: vec2(fb_w / 2.0, fb_h / 2.0),
            zoom: vec2(2.0 / fb_w, 2.0 / fb_h),
            ..Default::default()
        });
        clear_background(Color::new(0.02, 0.02, 0.03, 1.0));
        grid.draw(&game_rt.texture, ox, oy, vw, vh);
        set_default_camera();

        // Only the build version remains screen-space; every child screen is
        // drawn into the 320x200 target so it goes through the grid shader.
        let (lw, lh) = (screen_width(), screen_height());
        let ver = format!("v{VERSION}");
        let vm = measure_text(&ver, None, 16, 1.0);
        draw_text(
            &ver,
            lw - vm.width - 10.0,
            lh - 8.0,
            16.0,
            Color::new(0.75, 0.75, 0.8, 0.85),
        );

        if let Some(dir) = &opts.record {
            let now = get_time();
            if now >= record_next {
                let path = format!("{dir}/frame-{record_i:04}.png");
                get_screen_data().export_png(&path);
                record_i += 1;
                record_next += 1.0 / opts.record_fps as f64;
            }
        }

        if frame >= opts.frames {
            if let Some(path) = &opts.shot {
                get_screen_data().export_png(path);
                eprintln!("wrote {path}");
            }
            if opts.grid_check {
                let img = get_screen_data();
                let s = (vw / 320.0).round() as i32;
                let (mis, total, px, py) = check_grid_frame(&img, ox, oy, s, grid.gap_hard);
                eprintln!(
                    "grid-check: framebuffer {:.0}x{:.0}, scale {}x, content {}px, gutter {}px, \
                     bar {}x{}, phase ({}, {}), mismatches {}/{}",
                    fb_w,
                    fb_h,
                    s,
                    s - grid.gap_hard,
                    grid.gap_hard,
                    40 * s,
                    10 * s,
                    px,
                    py,
                    mis,
                    total
                );
                if mis == 0 {
                    eprintln!("grid-check: PASS - every gutter is one physical pixel and on the lattice");
                } else {
                    eprintln!("grid-check: FAIL - {} pixels disagree with an integer lattice", mis);
                }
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

#[cfg(test)]
mod tests {
    use super::next_window_preset;

    #[test]
    fn window_preset_cycle() {
        assert_eq!(next_window_preset(960.0), (1280.0, 800.0));
        assert_eq!(next_window_preset(1280.0), (1600.0, 1000.0));
        assert_eq!(next_window_preset(1600.0), (960.0, 600.0));
    }
}
