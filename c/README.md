# Alien Alley - C / raylib

A third implementation of the same 320x200 game, written in C and rendered with
[raylib](https://www.raylib.com/). The Rust version uses macroquad/miniquad;
that stack is a Rust crate, so there is no literal C library equivalent.
raylib is the closest native-C OpenGL equivalent and keeps the same approach:

* one 320x200 render texture, drawn once per frame;
* nearest-neighbour textures and integer presentation scale;
* the same GLSL screen-door shader geometry as Rust (integer `gl_FragCoord`
  cells, one-pixel gutter, tone-mapped gain);
* the same PNG, WAV and Ogg assets from `assets/` as the other targets.

## Build (Windows x64)

Tested with **w64devkit 2.12** (GCC 16.2) and **raylib 6.2** for MinGW-w64.
Install/extract w64devkit and raylib anywhere, then:

```text
<w64devkit>/bin/gcc.exe c/alien_alley.c -std=c11 -O2 \
  -I<raylib>/include -L<raylib>/lib \
  -lraylib -lopengl32 -lgdi32 -lwinmm -o c/alien_alley.exe
```

Or, from `c/`:

```text
make RAYLIB_DIR=<raylib-root>
```

The C executable loads the shared `assets/` directory at runtime. Run it from
the repository root:

```text
c/alien_alley.exe --assets assets
```

or from `c/` with `make run`.

## Controls

Same as the other targets: arrows/WASD move, Space/Ctrl/Alt or left mouse fire,
`Space`/`Enter` advance the intro, `Space`/`Enter`/`K` start, `H` high scores,
typing/Backspace/Enter for a qualifying name, `G` grid, `[`/`]` gutter, `Esc`
quit. `--no-grid` starts with the grid off.

Useful test flags: `--state intro|title|play|scores|entry`, `--window WxH`,
`--frames N`, `--shot PATH`, `--no-audio`, `--shields 1..5`, `--seed N`.

## Where things live

| Concern | Location |
| --- | --- |
| assets | `load_assets()` and `assets/gfx/qb64/*`, `assets/audio/*`, `assets/font/ocra8.bin` |
| rules | `update_play()`, `game_update()`, constants at the top |
| screens | `draw_intro`, title branch in `game_draw`, `draw_high_scores` |
| text/chrome | `glyph`, `panel`, `panel_lines_pad` |
| grid | custom GLSL in `VS`/`FS`, `present()` |
| persistence | `load_scores`/`save_scores`, `AAHSCORE.DAT` beside the executable |

The source is deliberately one readable C file rather than a miniature engine:
the same responsibilities are separated by function, as the Rust modules are.

## Pixel comparison with Rust

Both programs were run at 1280x800 with the grid on, same static state, and the
screenshots compared directly. On the static screens, excluding the 16 px
version label, **every differing channel is at most 1/255** (renderer
rounding). Play is not frame-identical because the two runtimes deliver
different `dt` values (star scroll) and random positions; its layout and rules
match. Exact-pixel rates:

| Scene | Exactly identical | Max channel delta outside version label |
| --- | ---: | ---: |
| Intro | 99.18% | 1 |
| Title | 96.47% | 1 |
| High scores | 96.39% | 1 |
| Name entry | 96.08% | 1 |
| Gameplay (same seed/frame count) | 98.34% | 221 (star scroll frame and random positions differ) |

The version label is the only larger difference: Rust uses macroquad's built-in
font at 16 px, C uses raylib's built-in font. Everything inside the 320x200
target - art, HUD, bitmap font, gold shadow, chrome panels, red dither, grid -
matches within a single 8-bit step.

## Deliberate C differences

* raylib instead of macroquad/miniquad (Rust-only graphics stack).
* Assets are loaded from `assets/` rather than embedded in the executable.
* Only the hard integer grid is implemented; Rust's `--grid-check`, soft mode
  and gain override are developer diagnostics not needed for the game.
* Window/DPI scaling uses raylib's framebuffer; the pixel comparison above is
  at 100% DPI. Rust's explicit physical-framebuffer handling remains the more
  robust high-DPI path.
* The version label uses raylib's font, hence the larger diff in that corner.

raylib is zlib-licensed and is not vendored in this repository. See
https://www.raylib.com/ for its license and build instructions.
