# Alien Alley — 1994 DOS shooter, rebuilt three ways

*Alien Alley* is a vertically scrolling space shooter released in 1994 with the
book **PC Game Programming Explorer** by Dave Roberts. This repository carries
three modern implementations built on the original art:

| Target | Entry point | What it is |
| --- | --- | --- |
| Desktop | `rust/` | Rust + [macroquad](https://macroquad.rs). One executable, all assets embedded, integer-scaled 320×200. Four enemy classes, waves/boss, combo and shield/rapid/bomb powerups. |
| Native C | `c/` | C + [raylib](https://www.raylib.com/). Runtime `assets/`, 1994 baseline rules, 320×200 and screen-door shader. |
| Web | `alien-alley.html` | One self-contained HTML file with the same expanded gameplay and assets as the Rust desktop build; no server or external files. |
| Android | `rust/` + `rust/build-android.ps1` | v0.11.2 arm64 + x86_64 debug APK, touch controls and the expanded gameplay; tested in an API 33 emulator. |

**Play in a browser:** https://kevinelong.github.io/alien-alley/ - the same
self-contained file is committed as [`index.html`](index.html) for GitHub Pages.

**Download Windows:** https://github.com/kevinelong/alien-alley-releases/releases/latest
**Download Android debug APK:** [same release page](https://github.com/kevinelong/alien-alley-releases/releases/latest)

The web app links back here via **Source on GitHub** and **README / build notes**.

![Title screen](rust/shots/title.png)

![Gameplay](rust/shots/play.png)

All targets share the 1994 baseline: five shield segments, twin hero bolts, up
to four aliens, 10 points for a baseline Grunt kill, a wrapping 10×8 window of
the original 10×32 star map, and the three MIDI tracks rendered to Ogg. The HUD,
title page, ships, planets and explosions are the original PCX art, converted
once and shared across the targets.

The **Rust desktop, web app and Android APK carry the expanded gameplay layer**:
four enemy classes, wave formations, shield/rapid-fire/super-bomb drops, a kill
combo, hit-stop/sparks/flashes, and an every-fifth-wave boss whose second phase
fans spread fire. The C port still runs the 1994 baseline. Rules, feedback, the Bomber damage state and the recorded
demo are documented in
[`docs/ENEMY-POWERUPS.md`](docs/ENEMY-POWERUPS.md).

## Credits

Kept on the 1994 title page and repeated here, because credit is the point:

| Role | Credit |
| --- | --- |
| Programming | David G. Roberts |
| Graphics | Kevin Long |
| MIDI music | James J. Black |
| Sound effects | David G. Roberts |

The game and the book's companion-disk material were released as freeware.
The credits stay with the work.

## Try it

**HTML**

```text
open alien-alley.html          # Windows
xdg-open alien-alley.html      # Linux
```

The file is 5.8 MB because the music is inside it. No network, no server, no
sibling files. Audio starts on your first key press or click, as browsers
require.

**Rust (Windows desktop today)**

```text
cd rust
cargo run --release
```

Controls: **WASD / arrows** move, **Space / Ctrl / Alt / left click** fire,
**Space / Enter** start, **R / Esc** restart or return to the title.

For a smoke test without a keyboard:

```text
cargo run --release -- --frames 150 --state play --shot shots/play.png --no-audio
```

## Controls

| Input | Action |
| --- | --- |
| `W` `A` `S` `D`, arrows | Move |
| `Space`, `Ctrl`, `Alt`, left click | Fire (edge-triggered, one volley per press) |
| `Space`, `Enter`, `K` (title) | Start |
| `R` | Restart a game |
| `F2` | Cycle window presets: 960×600 → 1280×800 → 1600×1000 |
| `F11` | Toggle fullscreen |
| `Esc` | Return to the title (Rust exits; HTML returns to title) |

## Repository layout

```text
alien-alley.html          generated single-file game (5.8 MB)
web/template.html         readable source of that page
rust/                     Cargo package, version 0.11.2
  src/main.rs             window, CLI, camera, overlays, frame loop
  src/game.rs             simulation + world/HUD drawing (ported rules)
  src/assets.rs           embedded textures, audio, music state
  src/grid.rs             screen-door / LCD grid shader
  shots/                  verification screenshots
assets/                   converted, shared assets
  gfx/qb64/               canonical game set (24 PNGs)
  gfx/book/               every 1994 PCX converted as-is
  gfx/sheets/             ALIENSPR/TILES cut via their .CSD descriptors
  audio/sfx|lmidi|music   WAV effects, original .mid, rendered .ogg
  manifest.json           per-file hashes, sizes, alpha mode, provenance
  palette.json            the original 256-colour VGA palette
  contact-sheet.png       visual index of the canonical set
docs/SCREEN-DOOR.md       grid effect: shader, HTML overlay, measurements
tools/
  convert_assets.py       PCX -> PNG (colour key baked into alpha), sheet slicer
  render_music.sh         MIDI -> Ogg (FluidSynth + FluidR3 GM + loudnorm)
  build_html.py           assets + template -> alien-alley.html
  fetch_upstream.sh       pinned clones + original archive (git-ignored)
NOTICE.md                 third-party provenance and licences
LICENSE.md                FSL-1.1-MIT for this repository's own work
```

`upstream/` is deliberately **not committed**. It is reproduced exactly with
`bash tools/fetch_upstream.sh` (pinned commits and SHA-256 checks), so the
build is reproducible without re-hosting the 1994 archive or the QB64 port.

## Where the code came from

Searched GitHub (`/search/repositories?q="alien alley"`), the fork network of
the one maintained port, and the original author's site. Everything found:

| Repo | Kind | Pinned commit | Pushed |
| --- | --- | --- | --- |
| [a740g/Alien-Alley](https://github.com/a740g/Alien-Alley) | QB64-PE source port (MIT), the maintained base | `a6cbc26` | 2026-11-02 |
| [kevinelong/Alien-Alley-64](https://github.com/kevinelong/Alien-Alley-64) | fork of the port | `04b42d5` | 2024-01-31 |
| [DinoByte10/Alien-Alley-64](https://github.com/DinoByte10/Alien-Alley-64) | fork, identical tip to the above | — | 2024-01-31 |
| [DualBrain/AlienAlleyQB64](https://github.com/DualBrain/AlienAlleyQB64) | fork, older single-frame art | `a317125` | 2023-02-05 |
| [tailscreatesstuff32/AlienAlleyQB64](https://github.com/tailscreatesstuff32/AlienAlleyQB64) | fork | `86feecce` | 2022-10-12 |
| [gzwplato/AlienAlleyFB](https://github.com/gzwplato/AlienAlleyFB) | FreeBASIC + Allegro 4 version | `648fe72` | 2021-07-29 |
| [VB6Hobbyst7/AlienAlleyFB](https://github.com/VB6Hobbyst7/AlienAlleyFB) | fork of the FreeBASIC version | — | 2021-07-29 |
| [kevinelong/AlienAlley](https://github.com/kevinelong/AlienAlley) | Java reimplementation (2025), PNG art only | `a8b492f` | 2025-06-09 |
| [droberts.com/pcgpex](http://www.droberts.com/pcgpex/) | original 1994 Turbo C source + PCX + MIDI | zips, SHA-256 in NOTICE | 1994 |

The lineage is stated by the port itself: Turbo C (1994) → FreeBASIC/Allegro →
QB64-PE. The 1994 archive has the real original: `BITBLT.C`, `ALIEN3.C`, the
PCX art, the `.8` raw samples and the MIDI files. That archive, not the forks,
is the authority for the rules and the assets.

## Asset pipeline

`tools/convert_assets.py` reads both the 1994 files and the port's re-cut set:

1. **PCX → RGBA PNG.** Each PCX is decoded through its own 256-colour palette.
   Sprites get alpha 0 wherever the pixel index is 0, because the original
   blitter tests exactly that (`if (*Bitmap != 0)` in `BITBLT.C`). Screens, HUD
   panels and digits were drawn with the *NoTransparent* blitter, so their
   black stays opaque.
2. **Sheet slicing.** `SPRITES/ALIENSPR.PCX` and `TILES.PCX` carry `.CSD` text
   maps (`name x1 y1 x2 y2`, inclusive). Each named rectangle becomes a PNG
   under `assets/gfx/sheets/`.
3. **Manifest.** Every output records its PCX source, both SHA-256 hashes,
   size, centre origin and alpha mode in `assets/manifest.json`. Re-running the
   converter is byte-stable.
4. **Music.** MIDI cannot be played by browsers or macroquad without a
   synthesiser, so `render_music.sh` renders the three tracks with FluidSynth
   and FluidR3 GM, normalises to −18 LUFS / −2 dBTP and encodes Ogg Vorbis. The
   original `.mid` files stay in `assets/audio/midi/`.
5. **Effects.** The 1994 `.8` files are raw 8-bit samples (5334 and 2207
   frames). The port ships the same audio as 11 kHz 16-bit mono WAV; those are
   used directly.

Measured conversions (this build):

* **82 PNGs** across the book set, the port set and the two sliced sheets.
* Sprites have alpha extremes `(0, 255)`; title/HUD/digits are fully opaque
  `(255, 255)`.
* `HERO`, `EXP1–EXP5`, `MISSILE`, `MTRAILU`, `STARS1`, `EARTH`, `TITLE` and
  digits `0–9` are pixel-identical between the 1994 PCX and the port's
  re-cut files. The port's `alien0` differs from `ALIEN.PCX` only in a small
  patch at `(4,18)–(28,20)`; both versions are kept.
* Music: intro 64.4 s, main 143.3 s, end 35.0 s; measured peaks −4.0, −3.1 and
  −7.0 dB after normalisation (no clipping).

## C port

The C target exists for comparison, not as a replacement for the Rust build.
macroquad/miniquad is a Rust crate, so a literal C graphics-core match is not
possible; **raylib** is the closest native-C equivalent and is used for the
window, textures, audio and OpenGL context. Both versions still render a
320×200 texture through the same custom integer-cell shader.

![C, Rust and JavaScript title comparison](docs/images/c-rust-js-compare.png)

Build (Windows, tested with w64devkit 2.12 and raylib 6.2):

```text
gcc c/alien_alley.c -std=c11 -O2 -Ic:/path/to/raylib/include \
  -Lc:/path/to/raylib/lib -lraylib -lopengl32 -lgdi32 -lwinmm \
  -o c/alien_alley.exe
```

Run from the repository root so the shared assets resolve:

```text
c/alien_alley.exe --assets assets
```

`c/README.md` maps functions, documents the build and lists the deliberate C
differences. Matched code excerpts for C, Rust and JavaScript:
[`docs/CODE-COMPARISON.md`](docs/CODE-COMPARISON.md). The port implements the intro, title, play, high-score table,
name entry, persistent scores, audio, collision and the screen-door grid.

### Pixel comparison

Rust and C were captured at 1280×800, same state, grid on, same frame count.
On the static screens, excluding the 16 px version label, **every differing
channel is within 1/255**; exact-pixel rates are 99.18% intro, 96.47% title,
96.39% scores and 96.08% entry. An early gameplay frame is 98.34% exact, but
stars scroll and random positions differ with each runtime's `dt`. The version
label is the only larger static difference because Rust uses macroquad's
built-in font and C uses raylib's. Art, HUD, bitmap text, shadows, chrome, red
dither and grid geometry are otherwise pixel-aligned.

## Deterministic sprite lab

`tools/sprite_lab.py` derives enemy variations from the original 32×31 alien
mask and generates animated powerup capsules. It snaps every colour to the VGA
palette, keeps index 0 transparent, and writes both modern RGBA PNGs and 8-bit
PCX files:

```text
python tools/sprite_lab.py --seed 1994 --stipple 0.36
```

Outputs:

- `assets/generated/enemies/` — 8 variants × 2 frames (PNG + PCX)
- `assets/generated/powerups/` — shield, rapid-fire, super-bomb and extra-life
  capsules × 4 pulse frames (PNG + PCX)
- `assets/generated/manifest.json` — seed, roles, palettes and frame paths
- `docs/images/sprite-lab-sheet.png` — labelled contact sheet

![Deterministic sprite contact sheet](docs/images/sprite-lab-sheet.png)

Same seed and stipple produce byte-identical outputs. `--stipple` controls how
strongly adjacent VGA ramp steps break up into the original's static/dithered
texture (default 0.36; 0.48 is the noisy upper bound). The enemy and powerup
sets are wired into the Rust desktop build and the single-file web app; see
[`docs/ENEMY-POWERUPS.md`](docs/ENEMY-POWERUPS.md).

## Fidelity check against the 1994 build

The original `ALIEN3.EXE` was run in DOSBox 0.74-3 at 640×400 with scaling off,
captured under Xvfb, and compared with the new targets at 320×200. The
comparison found four real discrepancies, all fixed:

| Item | 1994 measured | First build | Now |
| --- | --- | --- | --- |
| Shield bar | (96,180)–(135,189), solid | y=177, five dividers | exact |
| Score | 6 digits at x=237, y=182 | 5 digits at x=242, y=177 | exact |
| Hero start | y=85, centre of playfield | y=140 | y=85 |
| Gun blink | 0.143 s phase / 0.286 s full cycle (10 frames at 70 Hz) | 0.143 s phase (Rust); 0.28 s (early HTML) | 0.143 s phase / 0.286 s cycle |

Also confirmed: `cpanel.pcx` rows 0–30 (the 1994 status art) are pixel-identical
to `hud0.pcx` (9,600/9,600 px); the title art matches the DOS capture except for
DOSBox's 6-bit palette rounding (maximum channel delta 23); after the fixes the
shield bar measures (96,180)–(135,189) with 400 lime pixels and the score ink
lands at x 238–284, y 183–197 in both the DOS frame and the Rust frame.

![HUD comparison: 1994 DOS, Rust, HTML](docs/images/hud-compare.png)

![Full frames: 1994 DOS, Rust, HTML](docs/images/gameplay-compare.png)

Method, captures and the full measurement table: `docs/FIDELITY.md`.

## C, Rust and JavaScript: same goals, different tools

These are three implementations of the same 320×200 rules, screens and assets,
not three line-by-line translations. Read the comparison architecturally:

* **Look for the platform boundary.** C owns fixed arrays and draws through
  raylib; Rust owns its state through `Game` and draws through macroquad;
  JavaScript owns objects and draws to a 320×200 Canvas2D.
* **Watch rendering setup before comparing pixels.** C and Rust use a 320×200
  render target plus integer physical scaling; JavaScript uses a canvas plus a
  device-pixel overlay tile. Texture filtering, letterbox origin and grid phase
  matter more than the language.
* **Persistence and input are deliberately different.** Desktop Rust and C use
  a file; HTML uses `localStorage`; Android uses its app cache and a touch
  keyboard. A shared algorithm does not imply a shared I/O path.
* **C loads `assets/` at runtime; Rust and HTML embed it.** A C screenshot test
  must run from the repository root (or pass `--assets`).
* **Numeric types are not interchangeable.** C/Rust use `f32` and a fixed
  xorshift RNG; JavaScript uses doubles and a separate RNG, so random star and
  alien positions are not frame-identical even when the rules are.

### Architecture at a glance

| Concern | C / raylib | Rust / macroquad | JavaScript / canvas |
| --- | --- | --- | --- |
| Build | w64devkit + raylib 6.2 | Cargo + macroquad | browser, no build |
| Assets | loaded from `assets/` at runtime | `include_bytes!` at compile time | base64 data URIs in one HTML file |
| Rules | `update_play`, `game_update` | `Game::update_play` | section 5 of the page script |
| Draw target | `RenderTexture2D` 320×200 | 320×200 render target | `<canvas width=320 height=200>` |
| Scaling | raylib window + integer letterbox | physical-pixel `Camera2D` + integer origin | CSS/device-pixel integer scale |
| Screen-door | custom GLSL, integer `gl_FragCoord` cells | custom GLSL, integer `gl_FragCoord` cells | device-pixel overlay tile |
| Text | shared 8×8 bitmap atlas | shared 8×8 bitmap atlas | shared 8×8 bitmap atlas |
| Audio | raylib `Music`/`Sound` streams | macroquad `Sound` | `<audio>` elements, gesture unlock |
| High scores | `AAHSCORE.DAT` beside exe | `AAHSCORE.DAT` beside exe | `localStorage` |

Android reuses the **Rust** column: same `game.rs`, plus a NativeActivity,
touch input and `$TMPDIR/AAHSCORE.DAT`. There is no separate Android rules
implementation.

### Key functions, side by side

Representative idioms only; the complete matched excerpts are in
[`docs/CODE-COMPARISON.md`](docs/CODE-COMPARISON.md).

| Operation | C / raylib | Rust / macroquad | JavaScript / canvas |
| --- | --- | --- | --- |
| Sprite collision | `fabsf(a.x-b.x) < 16.0f && fabsf(a.y-b.y) < 15.0f` | `(a.x-b.x).abs() < 16.0 && (a.y-b.y).abs() < 15.0` | `Math.abs(a.x-b.x) < 16 && Math.abs(a.y-b.y) < 15` |
| Text shadow | `DrawTexturePro(..., x+2, y+2, BLACK)` | `draw_texture_ex(..., x+2, y+2, BLACK, ...)` | `g.fillRect(col+2, row+2, 1, 1)` |
| Gold row fill | `DrawTexturePro(font, row, GOLD_ROWS[row])` | `draw_texture_ex(font, row, gold[row])` | `g.fillStyle = GOLD_ROWS[row]` |
| Screen-door cell | `int px = (int)gl_FragCoord.x - origin.x` | same integer GLSL cell math | `ctx.drawImage(tile, ...)` under the canvas |
| Score storage | `fopen` / `fprintf` into `AAHSCORE.DAT` | `std::fs::write` into `AAHSCORE.DAT` | `localStorage.setItem(HS_KEY, ...)` |
| Frame loop | `while (!WindowShouldClose())` | `loop { next_frame().await }` | `requestAnimationFrame(frame)` |

### Detailed differences

**Rendering and pixel geometry.** All three draw a 320×200 logical frame and
scale it up. C and Rust share the same plan: a 320×200 render target, nearest
filtering, an integer scale, and a GLSL screen-door pass driven by integer
`gl_FragCoord` math. C gets that through raylib's `RenderTexture2D`; Rust uses
macroquad's render target and physical-framebuffer camera. HTML has no render
target: it draws directly into a 320×200 canvas and composites a prebuilt tile
above it, using a device-pixel backing store when available. At the same
4× pitch the Rust and C static screenshots are within 1/255 per channel on
every non-version pixel; the version label differs because the two libraries
use different built-in fonts. HTML now applies the same tone curve through a
256-entry LUT; at 4× its mean channel values are within 0.1–0.2 of Rust. Its
grid remains a compositor layer, so exact pixels can still differ at text and
version-label edges.

**Data, math and randomness.** C uses fixed-capacity arrays and avoids
per-frame allocation. Rust uses `Vec`, `String` and ownership to make the same
state safe to mutate. JavaScript uses arrays of plain objects and a garbage
collector. C and Rust use the same fixed xorshift RNG and collision rectangles;
JavaScript has its own RNG and object layout, so two captures at the same frame
count can show different stars or alien drift. Treat screenshots as rule
verification, not frame-hash verification.

**Input and platform lifecycle.** Desktop C and Rust poll the keyboard and
mouse on a frame clock. HTML receives browser key/pointer events and needs a
gesture to unlock audio. Android sends touch events through the Rust game;
mouse taps are routed through the same virtual-screen point for emulator
testing, with a short same-position debounce so one tap cannot perform two
actions. High-score entry adds an in-game 10×4 A-Z/0-9 keyboard. Gamepad
support is still absent on every platform.

**Assets, audio and persistence.** Rust embeds art and audio with
`include_bytes!`; HTML embeds them as data URIs; C loads the shared `assets/`
directory at runtime. Audio is macroquad streams, raylib streams, or `<audio>`
elements respectively. Scores share the original ten-line format on C/Rust,
`localStorage` on the web, and the app cache on Android; paths differ because
the Android executable lives on a read-only system path.

**Build and portability.** C is one file plus raylib; Rust is a Cargo package;
HTML is one generated file with no server. Android sits on the Rust build but
adds the historical `cargo-quad-apk` toolchain, NDK shims, JDK 8, build-tools
30 and an APK library-name repack. Those are packaging details, not game
architecture. The C port is a comparison target and source build; the Windows
release asset remains the Rust build.

Shared constants (identical in all three): 320×200 native, 170 px playfield,
32 px tiles, 10×8 wrapping map, spawns every 1.1–2.3 s, up to 4 aliens, hero
150 px/s, alien fall 100 px/s, hero bolt 300 px/s, alien bolt 200 px/s,
starfield 70 px/s, 1.7 s alien fire lockout, 5 shields, 10 points per alien.

Deliberate differences from 1994, stated once and applied in all three:

* Collision uses rectangular hitboxes (full sprite 32×31, half-extents 16×15)
  instead of the original per-pixel bitmap masks. The cost is lower on phones
  and bolts touching the wings register.
* Shields use the 1994 five-segment rule. The 2026 port rebalanced to 80 units
  with 5 damage per hit; that was not adopted.
* High scores persist: C and desktop Rust write `AAHSCORE.DAT` in the original
  `%-20s %d` format; HTML uses `localStorage`; Android uses its app cache.
* Desktop input is keyboard + mouse; Android adds touch and an on-screen
  high-score keyboard. Gamepad support remains future work.

## Regression tests

```text
python tools/run_regressions.py
```

Coverage map: [`docs/REGRESSIONS.md`](docs/REGRESSIONS.md). Visual audit with measurements and recommendations: [`docs/VISUAL-AUDIT-2026-12-12.md`](docs/VISUAL-AUDIT-2026-12-12.md).

## Verification

What was actually run, with results:

* `python tools/convert_assets.py` → 82 PNGs, 8 audio entries, manifest.
* `bash tools/render_music.sh` (WSL, FluidSynth + FluidR3 GM, ffmpeg) → three
  Ogg tracks with the levels above.
* `cargo build` and `cargo build --release` → clean; release binary **5.7 MB**
  with all art and audio inside.
* C: GCC 16.2 + raylib 6.2 build clean; title/intro/scores/entry screenshots
  within a 1/255 channel delta of Rust on every static screen (version label
  excepted); see `c/README.md`.
* `alien-alley.exe --frames N --shot PATH` → title, gameplay and game-over
  screenshots at 960×600 in `rust/shots/`. The debug and release binaries both
  start with audio enabled (Ogg decoding verified by the absence of load
  errors).
* `python tools/build_html.py` twice → identical SHA-256 (deterministic output).
* Page loaded in headless Chrome 158 over CDP: **34 embedded assets**, no
  console errors; scripted key input started a game, moved the ship, fired, and
  scored **60 points** (six kills), with the HUD updating and shields intact.
  A headless-only artefact was found and worked around for the test: hidden
  tabs throttle `requestAnimationFrame`, so the tab was brought to the front
  before timing the simulation.

## Build the derived files

```text
bash tools/fetch_upstream.sh     # once; populates git-ignored upstream/
python tools/convert_assets.py   # PCX -> PNG + manifest
bash tools/render_music.sh       # MIDI -> Ogg (needs fluidsynth + ffmpeg)
python tools/build_html.py       # -> alien-alley.html
cd rust && cargo build --release # -> target/release/alien-alley.exe
# C (see c/README.md; w64devkit + raylib)
gcc c/alien_alley.c -std=c11 -O2 -I<raylib>/include -L<raylib>/lib \
  -lraylib -lopengl32 -lgdi32 -lwinmm -o c/alien_alley.exe
```

The HTML page documents the pipeline, the engine and the trade-offs in plain
English as you scroll; its script is sectioned and commented, and the Rust
modules carry the same explanations at the top of each file.

## Android

The v0.11.2 debug APK is attached to the [latest release](https://github.com/kevinelong/alien-alley-releases/releases/latest) and runs in an API 33 emulator:

```text
rust/target/android-artifacts/debug/apk/alien-alley.apk
```

- arm64-v8a + x86_64, minSdk 26, targetSdk 33, landscape/fullscreen.
- Touch: drag to move, tap to fire; tap intro/title/scores to advance.
- High-score name entry uses an in-game A-Z/0-9 touch keyboard; scores persist
  in the Android app cache.
- Includes the enemy classes, powerups, waves/boss/combo overlays and smooth planets.
- Assets remain embedded.
- Build: `rust/build-android.ps1`; toolchain workarounds and install steps are
  in [`docs/ANDROID.md`](docs/ANDROID.md).

![Alien Alley 0.11.2 on the Android emulator](docs/images/android-0.11.2-title.png)

## Screen-door grid

The game optionally adds an LCD pixel grid to all three targets, using integer
pitch geometry: at scale `s` each virtual pixel is a `k = s-1` square aperture
plus a 1 px black gutter on its right and bottom, so the pitch is `s × s`, the
content is `k × k`, the output stays 16:10, and every edge lands on a device
pixel. RGB needs `k >= 3` (s >= 4); 1280×800 is the smallest RGB pitch, and 4×
content needs 1600×1000. Letterbox offsets are floored to integers.

Rust applies luminance compensation `(s/k)²` through a tone curve, so highlights
never clip. HTML uses a static tile composited with `mix-blend-mode: multiply`
and a small 320×200 canvas brightness pass (no full-screen CSS filter).

HTML also has a **device-pixel** grid mode (`L` toggles device/CSS): it chooses
an integer device pitch, sizes the canvas backing in device pixels, and builds
the tile at that pitch. At fractional DPR 2.625 the CSS method yields a 10.5 px
pitch with alternating 2/3 px gutters; device mode holds 10 content + 1 gutter.
Comparison and measurements: `docs/HTML-DEVICE-GRID.md`. Full-resolution viewer:
`docs/grid-viewer.html`.

![Grid comparison: Rust off/on, HTML off/on](docs/images/grid-compare.png)

Rust renders into the physical framebuffer (`high_dpi`), maps one world unit to
one device pixel, and computes the grid from integer `gl_FragCoord` values —
not `fract(uv)` — so gutters cannot round away at any scale. The grid is on by
default and stays on at lower resolutions (3× uses 2 content + 1 gutter, 2×
uses 1 + 1) instead of resizing the window. `--grid-check` verifies the captured framebuffer:
0 mismatches at 1280×800 (6,400 px), 1600×1000 (10,000), 1920×1200 (14,400) and
an odd 1281×800 window.

Measured at 1280×800 (4×): Rust debug uncapped 2,803.8 fps off vs 2,797.4 fps on
(0.2%); HTML grid overlay 60.3 fps on play and child screens,
the same as grid off - brightness is applied in a 320×200 canvas pass (`J`
toggles it). `G` toggles the grid (on by default; `--no-grid` starts without it),
`U` switches RGB/monochrome in HTML, `[`/`]` tune the Rust gap.

The repository also keeps eight treatments for side-by-side comparison at 1:1 device
pixels, including linear-gain clipping, tone-mapped gain, mono/RGB and the soft
virtual-unit mask. Full math, lattice measurements and reproduction commands:
`docs/SCREEN-DOOR.md`.

## Background planets

The Rust build keeps Earth outside the random star map as independent
`Planet` entities with continuous positions and off-screen-only respawns. This
removes the tile-row/map-wrap hop. See [`docs/PLANETS.md`](docs/PLANETS.md);
`--demo-planet` is the repeatable pass.

## Child screens

The 1994 flow is restored, not just the shooter:

- two **intro credit pages** (Coriolis Group Books Presents; A Dave Roberts
  Production), skippable,
- **title** with `H` for scores,
- **high-score table** (10 entries, 20-char names, default presidents),
- **name entry** when a score beats tenth place, with backspace and Enter,
- death returns to name entry/title as the original did; the invented
  "GAME OVER" overlay is gone.

Tables persist to `AAHSCORE.DAT` next to the Rust executable (original
`%-20s %d` format) and to `localStorage` in HTML. All of these screens are drawn
inside the 320×200 target with an OCR-A-style 8×8 bitmap font, the sampled
gold gradient and a +2/+2 black floating shadow, so the screen-door grid cuts
solid pixels exactly as it does in the title art.

![Child screens: Rust and HTML](docs/images/child-screens.png)

Details and source mapping: `docs/CHILD-SCREENS.md`.

## Licensing

The new code and documentation here are FSL-1.1-MIT (`LICENSE.md`). The original
game and its companion-disk material were released as freeware by the rights
holders, with credits retained: game © 1994 David G. Roberts, graphics © Kevin
Long, music © James J. Black, QB64-PE port © 2026 Samuel Gomes (MIT).
`NOTICE.md` records the exact credits, hashes and licence texts. Keep the
credits attached when redistributing.

## Version

`0.11.2` — visual polish: softer/shorter phase flash, ENRAGED label moved below the boss card, normal wave banners moved off the hero, and a distinct 2× Elite command-ship boss. `0.11.1` — Rapid Fire fix: fire key/pointer input now feeds both held state and tap edges, so auto-fire works while held and a tap still fires during cooldown. `0.11.0` — wave formations (VEE/PINCER/ESCORT/SWARM), two-phase boss with ENRAGED spread fire, and a hit-stop/spark/flash juice pass; HTML, Windows and Android carry the same layer. `0.10.1` — background planets are independent scrolling entities with off-screen-only respawns, removing the star-map tile hop; the Android APK and Windows v0.10.1 release carry the full expanded gameplay. `0.10.0` — F2 window-preset cycle (960×600 / 1280×800 / 1600×1000) and F11 fullscreen. `0.9.0` — Rust desktop wave/boss/combo overlays: eight-alien waves, a boss every fifth wave with a top health bar, combo multiplier and wave banners; later included in Windows v0.10.1. `0.8.0` — Rust desktop Windows release: four enemy classes (Grunt, Scout,
Raider, Bomber), shield/rapid-fire/super-bomb powerups, pickup toast/burst/chime,
the Bomber hit flash/health pips/scar, wave/combo overlays and the every-fifth-wave
boss. At that point C, HTML and Android were still 0.7.0; HTML and Android gained the layer in 0.10.1, while C remains the baseline. Overlay layout
was verified at 1280×800 and 960×600 (`docs/images/overlays-*.png`). `0.7.0` — GitHub Pages entry point (`index.html`) and live web app. `0.6.1` — HTML gun-blink rate aligned with Rust/1994 (1/7 s). `0.6.0` — the screen-door grid is on by default at every window size; low
resolutions use the mono 2+1/1+1 pitch instead of being auto-resized. Use
`--no-grid` to start without it. `0.5.10` — `--shields 1..5` test override, for proving hits with fewer shields.
`0.5.9` — alien bolts now hit the full 32×31 hero extents; the old 9px
half-width let the ±10/11 px bolts pass through the wings. `0.5.8` — high-score prompt is title case: `Press Any Key`.
`0.5.7` — title prompt in title case: `Space: To Play    H: For High Scores`;
the HTML RGB/mono grid toggle moves from `H` to `U`. `0.5.6` — grid startup targeted 1284×804 at 150% DPI (superseded by 0.6.0,
which no longer resizes for low pitches). `0.5.5` — child-screen text uses the PCX intent: a **+2/+2 black floating
shadow** (fit: 91% precision, 100% recall of black pixels) and a vertical gold
gradient (252,140,0 edge -> 252,252,0 centre -> 252,180,0 lower edge), with
one extra horizontal pixel to match the title font's 2px stems. `0.5.4` — red fill is a random 1:1 field sampled from the exact blank-patch
palette (no tiling); corners reduced to the original ~3px radius with sampled
dark dither accents (60-152 grey); outer right rim 216, middle right 168.
`0.5.3` — corners are filled rounded chrome (no background gaps), the red fill
is the exact 50×20 blank patch cropped from the title PCX at (93,135) - no
synthetic palette, no black/noise masks - and the drop shadow follows the
rounded shape. `0.5.2` — chrome refined from the title art: bright 236 outer rim, middle
ring lit top-left (top 184, left 200), inner bevel light top-left (168) and
dark bottom-right (132), chamfered corners, a hard black +2/+3 drop shadow,
and balanced 8px interior padding (3-6px on constrained panels). `0.5.1` — grid shortcuts (`G`, `[`/`]` in Rust; `G/H/J/L` in HTML) are
disabled while the high-score name is being typed, so names containing those
letters no longer toggle the effect. `0.5.0` — child-screen text is wrapped in the title-art chrome/red panels
(`panel`/`panel_lines` in Rust, `drawPanel`/`panelLines` in HTML), using an
original 8×8 OCR-A-style bitmap font approximated from the title lettering
(full printable ASCII in `assets/font/ocra8.bin`; no third-party font file is
redistributed). 0.4.2 introduced hard bitmap text. `0.4.1` fixed integer
placement.
`0.4.0` — added the original child screens: intro credits, high-score table,
name entry, and the 1994 return-to-title flow; all gridded. 0.3.0 added the
HTML device-pixel grid mode; 0.2.0 added the screen-door grid; the 0.1.2
fidelity fixes remain in the same tree. One
constant is authoritative per target (`Cargo.toml` for Rust, the template for
HTML), and each target displays it (bottom-right of the native windows and of
the game canvas.
