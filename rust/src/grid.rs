//! Screen-door / LCD pixel grid, with two geometries for comparison.
//!
//! The game is 320x200. With square pixels that is 16:10 (1.6); the 4:3 CRT
//! look would require a 1.2 pixel aspect ratio and therefore non-square pixels,
//! which this project does not use. Every mode below keeps square pixels.
//!
//! ## Mode `hard` (default) — integer pitch
//! With integer presentation scale `s` (window pixels per virtual pixel):
//!
//! ```text
//! k = s - g                      content pixels per virtual pixel
//! g                              gutter, whole device pixels (default 1)
//! pitch = s x s                  (square)
//! content = k x k                (square)
//! effective resolution = 320k x 200k
//! ```
//!
//! The gutter is *inside* the pitch, on the right and bottom of each virtual
//! pixel, so lines sit exactly on the device-pixel lattice. There is no
//! resampling, no half-pixel origin, and no period that could beat against the
//! pixel grid. `k >= 3` is required for 1-pixel RGB subpixel bands; at s = 2 or
//! 3 the mode falls back to monochrome. Luminance is compensated by
//! `(s/k)^2` (1.78 at s=4) unless `--grid-gain` overrides it; at full gain
//! saturated colours clip slightly, which is the price of a true black matrix.
//!
//! ## Mode `soft` — virtual-unit mask
//! The previous approach: `smoothstep` in virtual-pixel units, so the gap is a
//! fraction of a virtual pixel and partial device pixels are darkened. Pixels
//! remain square and alignment is still periodic, but the matrix is soft and
//! the effective aperture is not a whole number of device pixels. This is the
//! "aperture grille" look rather than a hard LCD matrix.
//!
//! Both modes work on a 320x200 RenderTarget and apply the effect in virtual
//! pixel space; the caller guarantees an integer scale and integer letterbox
//! offsets.
//!
//! Parameters are compiled into the shader (constants, not uniforms): on the
//! Windows OpenGL backend `Material::set_uniform` reported the custom uniforms
//! as missing, leaving them at zero and blacking the frame out.

use macroquad::prelude::*;

const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;

varying lowp vec2 uv;
varying lowp vec4 color;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
}
"#;

/// Hard mode: CELL = s, CONTENT = k, B1/B2 band boundaries, GAIN.
const FRAGMENT_HARD: &str = r#"#version 100
precision mediump float;

varying lowp vec4 color;
varying lowp vec2 uv;

uniform sampler2D Texture;

void main() {
    vec3 src = texture2D(Texture, uv).rgb * color.rgb;

    vec2 pos = fract(uv * vec2(320.0, 200.0)) * __CELL__;
    float in_x = 1.0 - step(__CONTENT__, pos.x);
    float in_y = 1.0 - step(__CONTENT__, pos.y);
    float inside = in_x * in_y;

    float x = floor(pos.x);
    vec3 sub = vec3(1.0);
#if __RGB__
    sub.r = x < __B1__ ? 1.0 : 0.72;
    sub.g = (x >= __B1__ && x < __B2__) ? 1.0 : 0.72;
    sub.b = x >= __B2__ ? 1.0 : 0.72;
#endif

    // Tone-mapped gain: at c=1 the output is 1 regardless of GAIN, so
    // highlights never clip; midtones get the compensation.
    vec3 boosted = src * __GAIN__ / (1.0 + src * (__GAIN__ - 1.0));
    gl_FragColor = vec4(boosted * sub * inside, 1.0);
}
"#;

/// Soft mode: GAPV is the edge width in virtual-pixel units, GAIN a multiplier.
const FRAGMENT_SOFT: &str = r#"#version 100
precision mediump float;

varying lowp vec4 color;
varying lowp vec2 uv;

uniform sampler2D Texture;

void main() {
    vec3 src = texture2D(Texture, uv).rgb * color.rgb;

    vec2 f = fract(uv * vec2(320.0, 200.0));
    vec2 edge = min(f, 1.0 - f);
    float gx = smoothstep(0.0, __GAPV__, edge.x);
    float gy = smoothstep(0.0, __GAPV__, edge.y);

    float band = floor(f.x * 3.0);
    vec3 sub = vec3(1.0);
#if __RGB__
    sub.r = band < 0.5 ? 1.0 : 0.72;
    sub.g = (band > 0.5 && band < 1.5) ? 1.0 : 0.72;
    sub.b = band > 1.5 ? 1.0 : 0.72;
#endif

    vec3 boosted = src * __GAIN__ / (1.0 + src * (__GAIN__ - 1.0));
    gl_FragColor = vec4(boosted * sub * (gx * gy), 1.0);
}
"#;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Hard,
    Soft,
}

pub struct Grid {
    pub enabled: bool,
    pub mode: Mode,
    pub gap_hard: i32,
    pub gap_soft: f32,
    pub gain_override: Option<f32>,
    pub subpixel: bool,
    scale: i32,
    compiled_key: Option<(i32, Mode, f32, f32, bool)>,
    material: Material,
}

fn compile_hard(cell: f32, gap: f32, gain: f32, subpixel: bool) -> Material {
    let content = (cell - gap).max(1.0);
    let rgb = subpixel && content >= 3.0;
    let b1 = (content / 3.0).round();
    let b2 = (content * 2.0 / 3.0).round();
    let source = FRAGMENT_HARD
        .replace("__CELL__", &format!("{:.1}", cell))
        .replace("__CONTENT__", &format!("{:.1}", content))
        .replace("__B1__", &format!("{:.1}", b1))
        .replace("__B2__", &format!("{:.1}", b2))
        .replace("__GAIN__", &format!("{:.4}", gain))
        .replace("__RGB__", if rgb { "1" } else { "0" });
    load_material(
        ShaderSource::Glsl { vertex: VERTEX, fragment: &source },
        Default::default(),
    )
    .expect("hard grid shader failed to compile")
}

fn compile_soft(gap_v: f32, gain: f32, subpixel: bool) -> Material {
    let source = FRAGMENT_SOFT
        .replace("__GAPV__", &format!("{:.4}", gap_v))
        .replace("__GAIN__", &format!("{:.4}", gain))
        .replace("__RGB__", if subpixel { "1" } else { "0" });
    load_material(
        ShaderSource::Glsl { vertex: VERTEX, fragment: &source },
        Default::default(),
    )
    .expect("soft grid shader failed to compile")
}

impl Grid {
    pub fn new(
        enabled: bool,
        mode: Mode,
        gap_hard: i32,
        gap_soft: f32,
        gain: Option<f32>,
        subpixel: bool,
    ) -> Self {
        let mut g = Self {
            enabled,
            mode,
            gap_hard: gap_hard.clamp(1, 3),
            gap_soft: gap_soft.clamp(0.01, 0.45),
            gain_override: gain,
            subpixel,
            scale: 4,
            compiled_key: None,
            material: compile_hard(4.0, 1.0, 1.7, subpixel),
        };
        g.prepare(4);
        g
    }

    /// Compile for the current scale/parameters if needed.
    pub fn prepare(&mut self, scale: i32) {
        let scale = scale.max(1);
        self.scale = scale;
        let (gap, gain) = match self.mode {
            Mode::Hard => {
                let gap = (self.gap_hard.min(scale - 1)).max(0) as f32;
                let content = (scale as f32 - gap).max(1.0);
                let gain = self
                    .gain_override
                    .unwrap_or((scale as f32 * scale as f32) / (content * content));
                (gap, gain)
            }
            Mode::Soft => (self.gap_soft, self.gain_override.unwrap_or(1.30)),
        };
        let key = (scale, self.mode, gap, gain, self.subpixel);
        if self.compiled_key == Some(key) {
            return;
        }
        self.material = match self.mode {
            Mode::Hard => compile_hard(scale as f32, gap, gain, self.subpixel),
            Mode::Soft => compile_soft(gap, gain, self.subpixel),
        };
        self.compiled_key = Some(key);
    }

    pub fn rebuild(&mut self) {
        self.compiled_key = None;
        self.prepare(self.scale);
    }

    /// Draw the 320x200 target at `(x,y)`, size `(w,h)`. `w/320` is the integer
    /// presentation scale used to compile the geometry.
    pub fn draw(&mut self, texture: &Texture2D, x: f32, y: f32, w: f32, h: f32) {
        self.prepare((w / 320.0).round() as i32);
        if self.enabled {
            gl_use_material(&self.material);
        }
        draw_texture_ex(
            texture,
            x,
            y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(w, h)),
                // Render targets are bottom-up relative to the screen camera.
                flip_y: true,
                ..Default::default()
            },
        );
        if self.enabled {
            gl_use_default_material();
        }
    }
}
