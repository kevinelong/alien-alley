# Screen-door / LCD pixel grid

Branch: `feature/screen-door-grid` (not merged to `main`).

Both targets now have an optional LCD-style grid over the 320×200 image:

* **Rust** — a fragment shader over a 320×200 render target.
* **HTML** — a pre-rendered tile multiplied over the canvas by the compositor.

The recipe is the one described for `perfect-retroshaders` / RetroArch's
`lcd-grid-v2`: a black matrix at each virtual pixel edge, three vertical RGB
subpixel bands, and brightness compensation.

## Side by side

![Rust gameplay: off / on](images/grid-rust.png)

![HTML gameplay: off / on](images/grid-html.png)

![All four: Rust off, Rust on, HTML off, HTML on](images/grid-compare.png)

Static comparison (the title screen is identical in both builds, so the only
difference is the effect):

![Title: Rust off/on, HTML off/on](images/grid-title-compare.png)

Captures are at 4× (1280×800): `rust/shots/grid/` and `fidelity/grid/`.

## Rust

`rust/src/grid.rs` draws the game into a 320×200 render target, then blits it
through a single-pass fragment shader. The pattern is computed in virtual-pixel
space (`fract(uv * 320x200)`), so it is locked to the art at every integer
scale.

* Soft black matrix: `smoothstep(0, gap, min(f, 1-f))` on each axis.
* RGB subpixels: three vertical bands, non-dominant channels at 0.72.
* Gain: default 1.30 to restore luminance.

Defaults: `gap = 0.16`, `gain = 1.30`, subpixels on.

Controls and flags:

```text
--grid                 start with the grid on
--grid-gap N           default 0.16 (virtual-pixel units)
--grid-gain N          default 1.30
--no-subpixel          black matrix only
--window 1280x800      exact 4x presentation for captures
--novsync              uncapped frame loop for measurement

G                      toggle live
[ ]                    gap -/+ 0.02 (recompiles the shader)
- =                    gain -/+ 0.05
```

Only the game image is gridded. Screen-space text (prompts, version) is drawn
after the blit and stays crisp.

### Why the parameters are compiled in

The first version used `Material::set_uniform` for gap/gain/subpixel. On the
Windows OpenGL backend those uniforms were reported as non-existent and the
frame came out black (the uniforms defaulted to zero). Passing the values as
preprocessor constants at compile time avoids that reflection path. `G` toggle
is free; changing gap/gain recompiles the tiny shader (milliseconds, keypress
only).

## HTML

The HTML page keeps its 320×200 canvas and adds a second canvas on top. Once
per integer scale it builds a small tile (one virtual pixel: RGB bands plus a
1 px, 55%-alpha black edge on the right and bottom), fills an overlay canvas
with it, and enables it with:

```css
#lcd { mix-blend-mode: multiply; }
.screen.lcd #game { filter: brightness(1.28) saturate(1.04); }
```

There is **no per-frame JavaScript pixel work**: the tile is static, the browser
composites the layer on the GPU, and the brightness filter is also a GPU pass.
`G` toggles it; `H` switches between RGB and monochrome; resizing rebuilds the
tile for the new integer scale.

## Performance

Both runs used the same machine and window size (1280×800, 4×):

| Build | Mode | Measurement | Result |
| --- | --- | --- | --- |
| Rust (debug, `--novsync`) | grid off | 601 frames | 0.246 s → **2,442.9 fps** |
| Rust (debug, `--novsync`) | grid on | 601 frames | 0.249 s → **2,409.1 fps** |
| HTML (Chrome 158 headless, 4×) | grid off | 121 rAF frames / 2 s | **60.5 fps** |
| HTML (Chrome 158 headless, 4×) | grid on | 121 rAF frames / 2 s | **60.4 fps** |

Rust costs 1.4% in an uncapped debug build; both figures are far above the
60 Hz cap. The HTML page is vsync-capped at 60 fps in both states, so the
measured cost is zero frames; the overlay adds one composited layer, not a
per-frame draw.

Caveat: the HTML numbers come from headless Chrome's compositor. A real display
could differ slightly in GPU compositing cost, but the frame loop is unchanged
and no JavaScript runs per frame for the effect.

## Limitations

* Grid strength is scale-dependent by construction: at 3× a 1-pixel gap is a
  third of a virtual pixel; at 4× it is a quarter. The Rust shader's gap is
  expressed in virtual-pixel units, so it scales the same way but is soft
  rather than hard.
* The HTML compositor version is a harder approximation than the smoothstep
  shader; the images above show the difference. Both are tunable (shader
  parameters / tile alpha and band factors).
* The effect covers the game image only. UI text is intentionally outside it.
* No moiré: presentation only uses integer scales.
