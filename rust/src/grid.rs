//! Screen-door / LCD pixel-grid post-processing.
//!
//! The game is drawn into a 320x200 render target, then that texture is drawn
//! to the window through this fragment shader. Because the pattern is built in
//! *virtual pixel* coordinates (`uv * 320x200`), it stays locked to the art at
//! any integer scale:
//!
//! * **Black matrix** — soft darkening at each virtual pixel's edges
//!   (`gap`, in virtual-pixel units) produces the visible inter-pixel gaps.
//! * **RGB subpixels** — each virtual pixel is split into three vertical
//!   bands; the non-dominant channels are attenuated to imitate LCD colour
//!   filters.
//! * **Brightness compensation** — `gain` (about 1.3-1.45) restores the
//!   luminance the mask removes.
//!
//! The recipe is the one used by `perfect-retroshaders` and RetroArch's
//! `lcd-grid-v2`, reduced to one pass with no lookup textures. Integer-only
//! presentation means the pattern cannot shimmer at fractional scales.
//!
//! ## Why the parameters are compiled in
//! The first version passed gap/gain/subpixel as shader uniforms. On the
//! Windows OpenGL backend `Material::set_uniform` reported them as
//! non-existent (the uniforms were optimised out of the linked program), and
//! the unset uniforms defaulted to zero, which blacked the frame out. Setting
//! the values as preprocessor constants at compile time sidesteps that
//! reflection path entirely. `rebuild()` recompiles when a key changes a
//! parameter; that is a few milliseconds and only happens on a keypress.
//!
//! The effect applies to the game image, not to the crisp screen-space text
//! drawn afterwards (prompts, version). That text is an affordance, not part
//! of the emulated screen.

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

const FRAGMENT: &str = r#"#version 100
precision mediump float;

varying lowp vec4 color;
varying lowp vec2 uv;

uniform sampler2D Texture;

void main() {
    vec3 src = texture2D(Texture, uv).rgb * color.rgb;

    // Position inside the virtual pixel (0..1 on each axis).
    vec2 f = fract(uv * vec2(320.0, 200.0));

    // Distance to the nearest pixel edge: 0 at the edge, 0.5 at the centre.
    vec2 edge = min(f, 1.0 - f);

    // Soft black matrix: 0 at the edge, 1 once past the gap.
    float gx = smoothstep(0.0, __GAP__, edge.x);
    float gy = smoothstep(0.0, __GAP__, edge.y);

    // Three vertical RGB bands. Attenuate the channels that are not the
    // band's dominant colour, imitating an LCD colour filter.
    __SUBPIXEL__

    gl_FragColor = vec4(src * sub * (gx * gy) * __GAIN__, 1.0);
}
"#;

fn compile(gap: f32, gain: f32, subpixel: bool) -> Material {
    let sub = if subpixel {
        r#"float band = floor(f.x * 3.0);
    vec3 sub = vec3(
        band < 0.5 ? 1.0 : 0.72,
        (band > 0.5 && band < 1.5) ? 1.0 : 0.72,
        band > 1.5 ? 1.0 : 0.72
    );"#
    } else {
        "vec3 sub = vec3(1.0);"
    };
    let source = FRAGMENT
        .replace("__GAP__", &format!("{:.4}", gap.max(0.001)))
        .replace("__GAIN__", &format!("{:.4}", gain.clamp(1.0, 2.5)))
        .replace("__SUBPIXEL__", sub);
    load_material(
        ShaderSource::Glsl {
            vertex: VERTEX,
            fragment: &source,
        },
        Default::default(),
    )
    .expect("LCD grid shader failed to compile")
}

/// Parameters mirror the CLI flags so the effect can be tuned without a rebuild.
pub struct Grid {
    pub enabled: bool,
    pub gap: f32,
    pub gain: f32,
    pub subpixel: bool,
    material: Material,
}

impl Grid {
    pub fn new(enabled: bool, gap: f32, gain: f32, subpixel: bool) -> Self {
        Self {
            enabled,
            gap,
            gain,
            subpixel,
            material: compile(gap, gain, subpixel),
        }
    }

    /// Recompile after a parameter change (keyboard tuning).
    pub fn rebuild(&mut self) {
        self.material = compile(self.gap, self.gain, self.subpixel);
    }

    /// Draw the 320x200 render target at `(x,y)` with size `(w,h)`.
    /// When disabled this is a plain nearest-neighbour blit.
    pub fn draw(&self, texture: &Texture2D, x: f32, y: f32, w: f32, h: f32) {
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
                // Render targets are stored bottom-up relative to the screen
                // camera; flip at blit time so the world is upright.
                flip_y: true,
                ..Default::default()
            },
        );
        if self.enabled {
            gl_use_default_material();
        }
    }
}
