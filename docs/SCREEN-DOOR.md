# Screen-door / LCD pixel grid — geometry, comparison, measurements

Shipped in v0.2.0 on `main`.

The goal was not just "add a grid": the grid has to sit exactly on the original
pixel lattice, keep square pixels and 16:10, and avoid moiré. Several treatments
were implemented and compared on the same frame at device-pixel resolution
before one was chosen as the default.

## Viewing at full resolution

* **Interactive:** open `docs/grid-viewer.html` in a browser (double-click; it
  references the captures in this repository). Two panes with independent
  selects, `Fit width` / `100% (1:1)` / 200-400% zoom, optional synced scroll,
  a wipe slider (`W`), swap (`S`) and fullscreen (`F`).
* **Plain PNG pairs at 1280×800:** `docs/images/grid-rust-full.png`,
  `docs/images/grid-html-full.png`.
* **Single captures:** `rust/shots/grid/` (Rust, including the eight treatment
  captures in `modes/`) and `fidelity/grid/` (HTML).

## The math

The game is 320×200. With square pixels that is **16:10 (1.6)**, which is the
aspect the art is presented at in the modern build. A 4:3 CRT would imply a
1.2:1 pixel aspect ratio, i.e. non-square pixels; that is not used because it
conflicts with "perfectly square".

Let `s` be the integer presentation scale (window pixels per virtual pixel):

```text
s = floor(min(window_w / 320, window_h / 200))     integer, >= 1
g = gutter width in device pixels                  integer, default 1
k = s - g                                          content pixels, >= 1
pitch   = s × s                                    square
content = k × k                                    square
output  = 320s × 200s                              aspect 16:10, no resampling
effective game resolution = 320k × 200k
```

The gutter occupies the **last row and column of each pitch**, so a virtual
pixel is a `k×k` square followed by black on the right and bottom. Because `s`,
`g`, `k` and the letterbox origins are integers:

* every virtual pixel is a whole number of device pixels in both axes;
* the grid period is exactly `s` device pixels — there is no fractional period,
  so it cannot beat with the pixel lattice (no moiré);
* nearest sampling is used and no texel lands on a half-pixel (the Rust window
  floors its letterbox offsets);
* content pixels stay square and the image aspect stays 16:10.

RGB subpixels need at least three content pixels per axis, so **RGB requires
`s >= 4`** (`k >= 3`). At `s = 2` or `3` the mode is monochrome.

| Window (16:10) | s | k = s−g | Mode | Effective content |
| --- | --- | --- | --- | --- |
| 960×600 | 3 | 2 | mono (too narrow for RGB) | 640×400 |
| **1280×800** | **4** | **3** | **RGB** | **960×600** |
| 1600×1000 | 5 | 4 | RGB | 1280×800 |
| 1920×1200 | 6 | 5 | RGB | 1600×1000 |
| 2240×1400 | 7 | 6 | RGB | 1920×1200 |

At 1280×800 the three content pixels per axis are the same 3× content a
960×600 no-grid window would show, with the one-pixel gutters around it.
Nothing is resampled or shrunk. The grid is on by default and no longer resizes
the window: a 960×600 window stays there at 3× with mono 2+1 cells. Without an
explicit `--window`, Rust defaults to 1284×804 (4×); `--no-grid` starts
without the pass. The HTML page computes the same values from its integer
device/CSS scale and reports the pitch under the canvas.

Luminance: removing the gutters leaves `k²/s²` of the emitting area (56% at
s=4). Rust compensates with `(s/k)²` applied through a tone curve
`c·g / (1 + c·(g−1))`, which leaves white at white and cannot clip. The HTML
build applies the same tone curve through a 256-entry LUT on the 320×200 canvas,
with the full `(s/k)²` gain and no clipping; `J` toggles it.

## Why the first Rust build looked wrong

Three separate defects produced the "terrible" Rust output while the HTML
version looked fine:

1. **Logical vs physical pixels.** macroquad's `screen_width()` returns
   framebuffer size divided by the DPI scale (logical points). On a Windows
   display at 125%/150%, the framebuffer was upscaled by the compositor, so a
   1 px gutter in logical space became 1.25/1.5 physical pixels and the
   compositor spread the remainder unevenly. Fixed with `high_dpi: true`, a
   camera that maps one world unit to one physical framebuffer pixel, and
   integer physical origins.
2. **`fract()` rounding at cell boundaries.** The shader computed the cell
   phase as `fract(uv * 320) * s`. Exactly on a boundary this can round to the
   next cell, so at 5x/6x individual gutters were skipped (found by the
   self-check: gaps missing at two columns). Replaced with integer
   `gl_FragCoord` arithmetic and baked origin/height: a cell index is computed
   with integer division, never from a float fraction.
3. **Grid below 4x.** Pressing `G` at 960x600 gives `s=3`, `k=2`: a coarse
   2x2 dot matrix with a 1px gutter. Early builds auto-grew the window to 4x;
   since 0.6.0 the grid stays on at the requested size (mono at 2x/3x) rather
   than resizing the window.

## Verification on the actual framebuffer

`--grid-check` renders the game, captures the framebuffer, and compares every
pixel of the solid shield bar against the expected integer lattice (trying all
phases). A skipped or fractional line shows up as a mismatch.

| Window | Framebuffer | s | k | Result |
| --- | --- | --- | --- | --- |
| 1280×800 | 1280×800 | 4 | 3 | **0 / 6,400 mismatches** |
| 1281×800 (odd margin) | 1281×800 | 4 | 3 | **0 / 6,400** |
| 1600×1000 | 1600×1000 | 5 | 4 | **0 / 10,000** |
| 1920×1200 | 1920×1200 | 6 | 5 | **0 / 14,400** |
| 960×600 | 960×600 | 3 | 2 | **0 / 3,600** |

The 5x capture `rust/shots/grid/on-5x.png` shows runs of exactly **4 content
pixels + 1 gutter**, 80 runs across the bar, with no exceptions.

## Treatments compared

All captures are the same frame (seed 7, 120 frames), 1280×800, 4× pitch. The
comparison sheets are 1:1 device pixels, not rescaled.

![HUD treatments at 1:1](images/grid-modes-hud.png)

![Gameplay treatments at 1:1](images/grid-modes-native.png)

| # | Treatment | Result |
| --- | --- | --- |
| 0 | No grid | control |
| 1 | Hard integer gutter, RGB, linear gain 1.78 | perfectly aligned, but clipped: lime bar turns yellow, whites flatten |
| 2 | Hard integer gutter, RGB, linear gain 1.35 | aligned, less clipping, still slightly hot |
| 3 | Hard integer gutter, RGB, **tone gain 1.78** | aligned, no clipping, hue preserved — **chosen default** |
| 4 | Hard integer gutter, RGB, tone gain 1.35 | aligned, dimmer |
| 5 | Hard integer gutter, mono, tone gain 1.35 | aligned, no colour fringing on 1 px glyphs |
| 6 | Soft virtual-unit mask, RGB, gain 1.30 | no clipping, but gaps are fractional pixels (not a whole-pixel matrix) |
| 7 | Soft virtual-unit mask, mono, gain 1.30 | subtle aperture-grille look, weakest "screen door" |

Two geometries survived:

* **Hard** (selected): exact integer aperture and gutter; the only treatment
  that satisfies "perfectly aligned with the original pixels" literally.
* **Soft**: periodic and square, but the darkening falls on partial device
  pixels; it reads as a soft aperture grille rather than an LCD matrix.

The linear-vs-tone captures show why compensation matters: a true black matrix
removes ~44% of the area at 4×; linear gain must either dim the image or clip
saturated colours. The tone curve recovers midtones without clipping.

## Final result

![Final Rust/HTML off and on](images/grid-compare.png)

Title, same treatments:

![Title comparison](images/grid-title-compare.png)

## Lattice verification

Measured from `rust/shots/grid/on.png` (1280×800, s=4):

* the shield bar alternates **3 content pixels + 1 black pixel** horizontally,
  repeated exactly to the well edge;
* every fourth row is a full black gutter row (720, 724, 728 …), and rows
  721–723, 725–727 are content rows — a `3×3` square aperture with a 1px gutter
  on the right and bottom;
* a HUD row reads `(R band, G band, B band, black)` repeated
  (`193,184,0 / 139,255,0 / 139,184,0 / 0,0,0` at tone gain), so the RGB split
  is inside the content area, not across the gutter;
* the image is 1280×800 = 1.6, and the letterbox origin is integer.

At 1600×1000 (s=5, k=4) the same bar reads four content pixels followed by one
black pixel, with full black gutter rows every fifth row; the RGB bands inside
the four content pixels are 1/2/1 pixels wide (rounded boundaries), still
aligned to whole pixels.

HTML overlay bitmap at 4×, one row of two pitches:

```text
[(255,184,184), (184,255,184), (184,184,255), (0,0,0)] repeated
```

The browser version builds the same `k=3, g=1` tile and reports
`LCD: RGB, 4x pitch (3px content + 1px gutter, gain on)`.

## Performance

1280×800 (4×), same machine:

| Build | Treatment | Measurement | Result |
| --- | --- | --- | --- |
| Rust debug, uncapped | grid off | 601 frames | 0.214 s → **2,803.8 fps** |
| Rust debug, uncapped | hard RGB, tone gain | 601 frames | 0.215 s → **2,797.4 fps** (0.2% cost) |
| HTML/Chrome 158 | grid off | 2 s rAF | **60.5 fps** |
| HTML/Chrome 158 | grid on, gain off (`J`) | 2 s rAF | **60.1 fps** |
| HTML/Chrome 158 | grid on, gain on, LUT pass | 2 s rAF | **60.3 fps** |

The grid itself costs no measurable frames in HTML: the overlay is one static
composited layer. Gain now runs as a 320×200 tone-curve LUT pass, so it is also within noise of
grid-off (60.3 fps); an earlier full-screen CSS filter cost ~2.5 fps and was
removed. Both builds use the same rational tone curve; Rust evaluates it inside
the shader, HTML via the LUT.

## Controls and flags

Rust:

```text
--grid                    accepted (grid is on by default)
--no-grid                 start with the grid off
--grid-mode hard|soft     hard = integer gutter (default), soft = virtual mask
--grid-gap N              hard: whole pixels 1..3; soft: 0.01..0.45 virtual px
--grid-gain N             override the automatic gain
--no-subpixel             monochrome matrix
--window WxH              choose an integer pitch (see table)

G toggle · [ ] gap · keys rebuild the shader; default window with no --window is 1284×804
```

HTML:

```text
G  grid on/off (on by default)
U  RGB / mono
J  brightness compensation on/off
```

## Limitations

* Grid strength is tied to the pitch: at 4× the gutter is 25% of the pitch; at
  7× it is 14%. This is deliberate and keeps the lattice exact.
* HTML and Rust share the same tone curve; residual colour differences come from
  texture filtering, text edges and the compositor overlay, not gain.
* The effect covers the 320×200 game image only; screen-space text is outside
  it.
* At `s < 4` there is no room for three content pixels, so RGB is unavailable.
