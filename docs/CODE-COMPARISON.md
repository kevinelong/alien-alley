# C, Rust and JavaScript: the same code, three ways

This page puts representative excerpts side by side. It is not a diff and does
not try to show every line; it shows where the three implementations make the
same decision in different language idioms. Excerpts are condensed for the
page and omit error handling/boilerplate; the line links point at the real
source, which remains authoritative.

Files:

- C: [`c/alien_alley.c`](../c/alien_alley.c)
- Rust: [`rust/src/game.rs`](../rust/src/game.rs), [`rust/src/grid.rs`](../rust/src/grid.rs)
- JavaScript: [`web/template.html`](../web/template.html)
- Build/graphics notes: [`../c/README.md`](../c/README.md)

Line links below point at the excerpts' starting points on `main`.

## 1. The simulation constants

**C** ([line 36](../c/alien_alley.c#L36))

```c
static const float HERO_SPEED = 150.0f;
static const float ALIEN_FALL = 100.0f;
static const float ALIEN_DRIFT = 100.0f;
static const float HERO_BOLT_SPEED = 300.0f;
static const float ALIEN_BOLT_SPEED = 200.0f;
static const float SCROLL_SPEED = 70.0f;
static const float GUN_BLINK = 1.0f / 7.0f;
static const float ALIEN_FIRE_LOCKOUT = 1.7f;
static const float DEATH_DELAY = 1.0f;
```

**Rust** ([game.rs:42](../rust/src/game.rs#L42))

```rust
const HERO_SPEED: f32 = 150.0;
const ALIEN_FALL: f32 = 100.0;
const ALIEN_DRIFT: f32 = 100.0;
const HERO_BOLT_SPEED: f32 = 300.0;
const ALIEN_BOLT_SPEED: f32 = 200.0;
const SCROLL_SPEED: f32 = 70.0;
const GUN_BLINK: f32 = 1.0 / 7.0;
const ALIEN_FIRE_LOCKOUT: f32 = 1.7;
const DEATH_DELAY: f32 = 1.0;
```

**JavaScript** ([template.html:555](../web/template.html#L555))

```js
const ALIEN_FALL = 100;
const ALIEN_DRIFT = 100;
const HERO_BOLT_SPEED = 300;
const ALIEN_BOLT_SPEED = 200;
const GUN_BLINK = 1 / 7;
const ALIEN_FIRE_LOCKOUT = 1.7;
const DEATH_DELAY = 1.0;
```

Why the shape differs: C needs a header block and typed constants; Rust makes
them immutable module constants; JavaScript uses `const` values in the page
script. The numbers are identical.

## 2. Collision: rectangle first, then the sprite footprint

**C** ([line 522](../c/alien_alley.c#L522))

```c
for (int i = 0; i < g->alien_count; i++) {
    for (int b = 0; b < g->hero_bolt_count; b++) {
        if (fabsf(g->aliens[i].x - g->hero_bolts[b].x) < 16.0f &&
            fabsf(g->aliens[i].y - g->hero_bolts[b].y) < 15.0f) {
            dead[i] = true;
            break;
        }
    }
}

/* ... enemy bolt vs hero ... */
if (fabsf(g->alien_bolts[b].x - g->hero_x) < 16.0f &&
    fabsf(g->alien_bolts[b].y - g->hero_y) < 15.0f) hit = true;
```

**Rust** ([game.rs:507](../rust/src/game.rs#L507))

```rust
for (ai, a) in self.aliens.iter().enumerate() {
    for b in &self.hero_bolts {
        if (a.x - b.x).abs() < 16.0 && (a.y - b.y).abs() < 15.0 {
            dead_aliens.push(ai);
            break;
        }
    }
}

let d = (b.x - self.hero_x).abs() < 16.0
    && (b.y - self.hero_y).abs() < 15.0;
```

**JavaScript** ([template.html:879](../web/template.html#L879))

```js
if (Math.abs(a.x - b.x) < 16 && Math.abs(a.y - b.y) < 15) {
  deadAliens.push(i);
  break;
}

const close =
  Math.abs(b.x - game.hero.x) < 16 &&
  Math.abs(b.y - game.hero.y) < 15;
```

All three use the same 32×31 sprite extents as a rectangular test
(16×15 half-extents). The 1994 game additionally tested the actual bitmap
pixels; none of the ports do that.

## 3. One glyph: black +2/+2 shadow, then a gold row gradient

**C** ([line 631](../c/alien_alley.c#L631))

```c
Rectangle src = {gx, gy, 8, 8};
Rectangle dst = {x + 2.0f, y + 2.0f, 8, 8};
DrawTexturePro(gfx.font, src, dst, (Vector2){0, 0}, 0.0f, BLACK);
for (int row = 0; row < 8; row++) {
    src = (Rectangle){gx, gy + (float)row, 8, 1};
    for (int dx = 0; dx < 2; dx++) {
        dst = (Rectangle){x + (float)dx, y + (float)row, 8, 1};
        DrawTexturePro(gfx.font, src, dst, (Vector2){0, 0}, 0.0f,
                       GOLD_ROWS[row]);
    }
}
```

**Rust** ([game.rs:605](../rust/src/game.rs#L605))

```rust
draw_texture_ex(&gfx.font, x + 2.0, y + 2.0, BLACK, DrawTextureParams {
    dest_size: Some(vec2(8.0, 8.0)),
    source: Some(Rect::new(gx, gy, 8.0, 8.0)),
    ..Default::default()
});
for (row, (r, g, b)) in gold.iter().enumerate() {
    for dx in [0.0, 1.0] {
        draw_texture_ex(&gfx.font, x + dx, y + row as f32,
            Color::new(*r as f32 / 255.0, *g as f32 / 255.0, *b as f32 / 255.0, 1.0),
            DrawTextureParams {
                dest_size: Some(vec2(8.0, 1.0)),
                source: Some(Rect::new(gx, gy + row as f32, 8.0, 1.0)),
                ..Default::default()
            });
    }
}
```

**JavaScript** ([template.html:1084](../web/template.html#L1084))

```js
function glyphSprite(ch) {
  const code = ch.charCodeAt(0);
  if (code > 127) return null;
  if (glyphCache.has(code)) return glyphCache.get(code);
  const c = document.createElement('canvas');
  c.width = 10; c.height = 10;
  const g = c.getContext('2d');
  // +2/+2 black copy of the glyph mask: the PCX text's floating shadow.
  g.fillStyle = '#000';
  for (let row = 0; row < 8; row++) {
    const bits = FONT8[code * 8 + row];
    for (let col = 0; col < 8; col++) {
      if (bits & (1 << col)) g.fillRect(col + 2, row + 2, 1, 1);
    }
  }
  // Gold vertical fill, emboldened one pixel horizontally like the title art.
  for (let row = 0; row < 8; row++) {
    const bits = FONT8[code * 8 + row];
    const [r, gg, b] = GOLD_ROWS[row];
    g.fillStyle = `rgb(${r},${gg},${b})`;
    for (let col = 0; col < 8; col++) {
      if (bits & (1 << col)) {
        g.fillRect(col, row, 1, 1);
        g.fillRect(col + 1, row, 1, 1);
      }
    }
  }
  glyphCache.set(code, c);
  return c;
}
```

The difference is mechanical: C and Rust draw from a texture atlas; JS paints
an offscreen glyph once and caches it. All three use the same 8×8 bitmap and
the same row colors.

## 4. Screen-door mask: integer device cells

**C** ([line 806](../c/alien_alley.c#L806))

```glsl
int px = int(floor(gl_FragCoord.x)) - int(uOrigin.x);
int py = int(uRes.y) - 1 - int(floor(gl_FragCoord.y)) - int(uOrigin.y);
int lx = px - (px / uCell) * uCell;
int ly = py - (py / uCell) * uCell;
float mask = (lx < uContent && ly < uContent) ? 1.0 : 0.0;

vec3 boosted = src * uGain / (1.0 + src * (uGain - 1.0));
finalColor = vec4(boosted * sub * mask, 1.0);
```

**Rust** ([grid.rs:62](../rust/src/grid.rs#L62))

```glsl
int px = int(floor(gl_FragCoord.x)) - __OX__;
int py = __FBH__ - 1 - int(floor(gl_FragCoord.y)) - __OY__;
int lx = px - (px / __CELL__) * __CELL__;
int ly = py - (py / __CELL__) * __CELL__;

bool inside = (lx < __CONTENT__) && (ly < __CONTENT__);
float mask = inside ? 1.0 : 0.0;
vec3 boosted = src * __GAIN__ / (1.0 + src * (__GAIN__ - 1.0));
```

**JavaScript** ([template.html:1359](../web/template.html#L1359))

```js
// Condensed tile geometry from buildLcd().
const s = lcd.scale;
const k = Math.max(1, s - 1);
tile.width = s;
tile.height = s;
const t = tile.getContext('2d');
t.fillStyle = '#000';
t.fillRect(k, 0, s - k, s);
t.fillRect(0, k, k, s - k);
```

C and Rust put the mask in a fragment shader because both render into a native
texture. JavaScript uses an overlay tile at device resolution; the browser
compositor multiplies it over the canvas. The geometry is the same: one
content square plus a one-pixel gutter.

## 5. High scores: file versus browser storage

**C** ([line 313](../c/alien_alley.c#L313))

```c
FILE *fp = fopen(path, "r");
if (!fp) { default_scores(g->highs); return; }
while (n < HS_LEN && fgets(line, sizeof line, fp)) {
    if (strlen(line) < 21) { fclose(fp); default_scores(g->highs); return; }
    memcpy(tmp[n].name, line, HS_NAME_MAX);
    tmp[n].score = (uint32_t)strtoul(line + HS_NAME_MAX, NULL, 10);
    n++;
}
```

**Rust** ([game.rs:104](../rust/src/game.rs#L104))

```rust
let text = match std::fs::read_to_string(path) {
    Ok(t) => t,
    Err(_) => return default_scores(),
};
for line in text.lines().take(HS_LEN) {
    if line.len() < 21 { return default_scores(); }
    let name = line[..HS_NAME_MAX].trim_end().to_string();
    let score = line[HS_NAME_MAX..].trim().parse::<u32>().ok()?;
    out.push(HighScore { name, score });
}
```

**JavaScript** ([template.html:643](../web/template.html#L643))

```js
const raw = localStorage.getItem(HS_KEY);
if (!raw) return defaultScores();
try {
  const rows = JSON.parse(raw);
  return rows.slice(0, HS_LEN).map(([name, score]) => ({ name, score }));
} catch {
  return defaultScores();
}
```

C and Rust share the original ten-line `AAHSCORE.DAT` format (20-char name,
integer score). JavaScript uses the same records in `localStorage`; the storage
medium differs, the game behavior does not.

## 6. Frame shape

**C** ([line 964](../c/alien_alley.c#L964))

```c
BeginTextureMode(target);
ClearBackground(BLACK);
game_draw(&game);
EndTextureMode();

ClearBackground(BLACK);
present();          // integer scale + grid shader
EndDrawing();
```

**Rust** ([main.rs:335](../rust/src/main.rs#L335))

```rust
set_camera(&game_camera_to_target);
clear_background(BLACK);
game.draw(&gfx);

set_camera(&physical_screen_camera);
clear_background(BLACK);
grid.draw(&game_rt.texture, ox, oy, vw, vh);
```

**JavaScript** ([template.html:1486](../web/template.html#L1486))

```js
function frame(now) {
  const dt = Math.min((now - last) / 1000, 0.05);
  last = now;
  if (imagesReady) {
    update(dt);
    draw();
  }
  requestAnimationFrame(frame);
}
```

All three cap `dt` at 50 ms, separate simulation from drawing and render the
game at 320×200 before the integer scale. C and Rust draw a native texture; JS
draws to a canvas and overlays the grid with a second canvas.

## What this comparison demonstrates

- The game rules are language-independent: the constants and rectangle tests
  are the same values in all three.
- The rendering target is the portability boundary: raylib's `RenderTexture2D`,
  macroquad's render target and a `<canvas>` all express the same 320×200
  framebuffer.
- Pixel output is nearly identical: static screens differ by at most one
  8-bit channel step, except the version label font. Gameplay screenshots also
  differ because `dt` and random positions are not frame-synchronized between
  runtimes.
- Storage, input and graphics libraries are the places where each language
  forces a design choice; those are documented rather than hidden.
