# Fidelity against the 1994 build

This is the measurement record behind the fidelity fixes in v0.1.2. The
reference is not a video or the modern port: it is the original
`ALIEN3.EXE` from the 1994 companion disk, run and captured frame by frame.

## Method

* **Emulator:** DOSBox 0.74-3 under Xvfb (`1024x768x24`), `output=surface`,
  `windowresolution=640x400`, `aspect=false`, `scaler=none`, `cycles=max`,
  `nosound=true`. The game renders 320x200; DOSBox presents it as an exact 2x
  nearest-neighbour 640x400 frame.
* **Capture:** `import -window <id>` (ImageMagick) on the 640x400 client area,
  then downscaled to 320x200 with nearest-neighbour before measuring.
* **New targets:** Rust debug build captured at 960x600 (3x) and downscaled to
  320x200; HTML captured directly from its 320x200 canvas via `toDataURL`.
* **Measurement:** pixel scans for the lime shield bar, yellow score ink, and
  HUD strips; HUD art compared against the converted PCX sources.

Captures and derived images live in `fidelity/original/` and are committed
with this document. The original game is freeware; the credits remain on its
title page (Programming: Dave Roberts, Graphics: Kevin Long, Music: James J.
Black, Sound Effects: Dave Roberts).

| File | What it is |
| --- | --- |
| `fidelity/original/dos-now.png` | 1994 title page, 640x400 DOSBox capture |
| `fidelity/original/dos-playA.png` | 1994 gameplay, full shields, first frame |
| `fidelity/original/dos-playB.png` | 1994 gameplay after a move and shots |
| `fidelity/original/rust-play-320.png` | Rust frame, 960x600 capture downscaled to 320x200 |
| `fidelity/original/html-title.png` | HTML title canvas, 320x200 |
| `fidelity/original/html-play.png` | HTML gameplay canvas, 320x200 |
| `docs/images/hud-compare.png` | HUD strips: DOS, Rust, HTML (4x) |
| `docs/images/gameplay-compare.png` | Full frames: DOS, Rust, HTML (2x) |

## What was wrong, and what it is now

| Item | 1994 measured (native px) | First build | Fixed |
| --- | --- | --- | --- |
| Shield bar | `x 96..135`, `y 180..189`, solid lime, 400 px | `y 177`, five dark dividers | `(96,180)-(135,189)`, 400 lime px, solid |
| Score digits | 6 digits, first at `x=237`, ink `238..284`, `y 183..197` | 5 digits at `x=242`, `y=177` | 6 digits at `237`, `y=182`; ink `238..284`, `y 183..197` |
| Hero start | `y=85` (centre of the 170 px playfield) | `y=140` | `y=85` |
| Gun blink | 0.143 s phase / 0.286 s full cycle (`GUN_BLINK_RATE 10` at 70 Hz) | 0.143 s phase (Rust); 0.28 s (early HTML) | 0.143 s phase / 0.286 s cycle |

Sources for the fixed values:

* Shield bar: `SHIELD_STATUS_LEFT 96`, `SHIELD_STATUS_TOP 10` relative to the
  170 px status origin (so 180), width `MAX_HERO_SHIELDS * 2 = 10` in the book
  source; the shipped executable measures 40 px wide, which matches the modern
  port's HUD well. The bar is one solid fill, not segments: palette entry 47
  `(163,255,0)` for live shields, entry 173 `(255,19,0)` for the remainder.
* Score: `SCORE_NUMBERS_LEFT 237`, `SCORE_NUMBERS_TOP 12` (status origin 170 ->
  182), six 8x7 slots drawn with `BltPlanarNoTransparent`.
* Hero: `Hero.x = (HeroXMin + HeroXMax)/2`, `Hero.y = (HeroYMin + HeroYMax)/2`
  = `(17+303)/2, (16+154)/2` = `(160, 85)`.
* Blink: `GUN_BLINK_RATE 10` frames at the game's ~35 Hz cadence.

## Art identity checks

| Element | Check | Result |
| --- | --- | --- |
| Status art | `cpanel.pcx` rows 0..30 vs `hud0.pcx` | **9,600 / 9,600 pixels identical** |
| Title | 1994 capture vs `title.png` | 31,525 / 64,000 exact; **every pixel within 23 levels** (DOSBox 6-bit palette rounding only); no structural difference |
| HUD (outside the dynamic bar/digits) | DOS vs Rust at 320x200 | within 30 levels for 99.9-100% of pixels; the 0.1% is the gun-blink phase (port frames hide the red gun pixels, the 1994 build blackens palette entry 8) |
| Sprites | book vs port frames | hero identical; five explosions identical; missile, trails, stars, earth, digits identical; alien differs only in 12 red wing-light pixels, which are the port's two blink phases |
| Sizes | HUD 320x30, playfield 170, sprites 32x31 | unchanged in both targets |

## Deliberate differences (not defects)

* **Square pixels.** The 1994 build ran on a 4:3 CRT; 320x200 was stretched
  vertically. Both new targets use square pixels at 16:10, the same choice the
  2026 QB64 port makes, so circles are circles and text is undistorted.
* **A visible start hint.** The HTML page and Rust window add "PRESS SPACE TO
  PLAY"; the 1994 title art relies on the menu text inside the image. The hint
  is an affordance, not a change to the art.
* **Blink implementation.** The original blackens palette entry 8 for ten
  frames, affecting every sprite gun at once. The ports ship two pre-rendered
  frames; the visual result is the same except that hidden gun pixels are
  transparent instead of black (invisible over the black starfield).
* **Collision.** Rectangular hitboxes replace per-pixel bitmap masks (full
  sprite 32×31, half-extents 16×15); bolts touching the wings register. Enemy
  fire removes one shield segment; colliding with an alien ends the run.
* **Shields model.** Five segments, one lost per hit, following the 1994 rule.
  The modern port's 80-point/5-damage rebalance was not adopted.
* **Powerup HUD capsules.** The 1994 build has no pickups. Both ports add a
  top-right status column of 20x20 powerup capsules, each with a 2 px drain
  bar underneath, stacked at y=4 (rapid fire, 8 s), y=30 (shield, 4 s after a
  shield pickup) and y=56 (super-bomb charge, 3 s after pickup). The original
  shield bar `(96,180)-(135,189)` and score digits are unchanged.
* **Random content.** Star placement, planet placement, alien spawn positions,
  fire timing and the moving alien/planet positions differ between captures by
  design; only the static rules and layout are compared.

## Reproduce

```bash
# 1994 reference (WSL, once)
sudo apt-get install dosbox xdotool imagemagick x11-utils
Xvfb :99 -screen 0 1024x768x24 &
DISPLAY=:99 dosbox -conf /tmp/db.conf   # config: 640x400, scaler=none, mount GAMESRC, ALIEN3.EXE
DISPLAY=:99 import -window <id> fidelity/original/dos-playA.png
```

The Rust capture is produced with the built-in screenshot flag:

```bash
cd rust
cargo run --release -- --frames 120 --state play --seed 7 --shot shots/play.png --no-audio
```

Then compare at 320x200 with the Python snippet recorded in this repository's
history; the measurements above are the numbers it prints.
