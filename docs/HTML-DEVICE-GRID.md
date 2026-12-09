# HTML grid: device-pixel mode vs CSS overlay

Branch: `feature/html-device-pixel-grid` (experiment; not merged).

The desktop HTML already had an integer **CSS** grid. The Rust fixes showed the
weak point: CSS pixels are not device pixels. This branch adds a **device**
mode and toggles between them with `L`, then measures both at fractional DPR.

Default on the branch: device mode.

## The two geometries

Let `s_css` be the integer CSS scale and `dpr` the device pixel ratio.

**CSS mode (old)**
```text
game backing 320x200  -> CSS 320*s_css  -> device 320*s_css*dpr
overlay tile: s_css CSS px, 1 CSS px gutter
device pitch = s_css * dpr          (may be fractional)
```

**Device mode (new)**
```text
choose s_dev = floor(min(avail_css_w*dpr/320, avail_css_h*dpr/200))   integer
CSS size     = 320*s_dev / dpr                                       (may be fractional CSS)
game backing 320x200 -> device 320*s_dev                            (integer)
overlay backing 320*s_dev device px, CSS size 320*s_dev/dpr         (1:1 device)
tile: s_dev device px, k = s_dev-1 content + 1 device gutter
```

Same rule as Rust: the box is a square `s_dev x s_dev` pitch with a `k x k`
square aperture and a whole-device-pixel gutter. No fractional period, no
compositor rounding of a 1 CSS px gap.

## Measurements by DPR

Viewport 1500×1400; grid on; screenshots at device resolution; the shield bar's
black runs measured in device pixels.

| DPR | CSS pitch (device px) | CSS gutter | Device pitch | Device gutter | Result |
| --- | --- | --- | --- | --- | --- |
| 1.25 | 5.0 | 1 px (compositor rounded) | 5 | 1 px | tie |
| 1.50 | 6.0 | 1 px | 6 | 1 px | tie |
| 1.75 | 7.0 | 1 px | 7 | 1 px | tie |
| **2.625** | **10.5** | **alternates 2/3 px** | **11** | **1 px** | **device wins** |

At 1.25/1.5/1.75 the nearest-neighbour compositor happens to round the CSS gap
to one device pixel, so both modes tie. At 2.625 a 4 CSS pitch is 10.5 device
px — impossible to draw with one uniform width — and the CSS mode splits it.

![Device vs CSS at DPR 2.625](images/html-device-vs-css.png)

Measured in the bar interior (x 100–136 native, one content row):

```text
device 2.625: gap widths {1: 36}          content {10: 35}
CSS    2.625: gap widths {2: 18, 3: 18}   content {8: 35}
```

The CSS mode also renders the **game image** at 10.5 device px per game pixel
at this DPR; device mode holds it at 11. It is the same class of defect the
Rust build had before its physical-framebuffer fix.

## What this does and does not fix

Fixed:
* grid gutters are always one device pixel;
* game pixels and grid share an integer device pitch;
* resizing/recomputing chooses a new integer device scale, so the page can be
  any size and still land on the lattice.

Not fixed by this mode:
* `canvas.toDataURL()` still does **not** include the separate overlay; capture
  would need the grid drawn into the game canvas;
* CSS `brightness()` is still linear (capped at 1.55) whereas Rust uses a tone
  curve; `J` toggles it;
* the overlay costs one composited layer (measured no loss at 60 fps:
  60.5 with grid, 58.0 with the brightness filter).

## Controls and check

```text
G  grid on/off
H  RGB / mono
J  brightness compensation
L  device mode / CSS mode (status line shows pitch, content, gutter, dpr)
```

Status examples:

```text
LCD device: RGB, 11x device pitch (10px content + 1px gutter, dpr 2.625, gain on)
LCD CSS:    RGB, 4x CSS pitch (3px content + 1px gutter, dpr 2.625, gain on)
```

## Reproduce

```text
# browser devtools: set device scale factor 2.625 (or use CDP setViewport)
open alien-alley.html
Space, then G; status shows device mode
L toggles CSS mode
screenshot #screen at device resolution, measure black runs on the shield bar
```

At DPR 2.625 the device capture gives a 3520×2200 element; the CSS capture
3360×2100. The committed captures are `fidelity/grid/html-{device,css}-2.625.png`.
