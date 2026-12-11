/* Alien Alley - C/raylib port of the Rust reference.
 *
 * Educational goals:
 *   - same 320x200 virtual screen and original PNG/WAV/Ogg assets;
 *   - same simulation constants, screens and collision rectangles;
 *   - same integer-pitch screen-door shader geometry;
 *   - raylib is used instead of macroquad/miniquad because macroquad is a
 *     Rust crate. Both ultimately draw a 320x200 texture through OpenGL.
 *
 * Build (Windows, w64devkit + raylib):
 *   gcc alien_alley.c -I<raylib>/include -L<raylib>/lib \
 *       -lraylib -lopengl32 -lgdi32 -lwinmm -o alien_alley.exe
 *
 * Run from the repository root so the shared assets are found, or pass
 * --assets <path>. Example:
 *   c/build/alien_alley.exe --state title --frames 30 --shot c/title.png
 */
#include "raylib.h"
#include <math.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define W 320.0f
#define H 200.0f
#define PLAY_H 170.0f
#define TILE 32
#define COLS 10
#define MAP_ROWS 8
#define MAX_ALIENS 4
#define MAX_BOLTS 64
#define MAX_BOOMS 8
#define HS_LEN 10
#define HS_NAME_MAX 20
#define VERSION "0.7.0"

static const float HERO_SPEED = 150.0f;
static const float ALIEN_FALL = 100.0f;
static const float ALIEN_DRIFT = 100.0f;
static const float HERO_BOLT_SPEED = 300.0f;
static const float ALIEN_BOLT_SPEED = 200.0f;
static const float SCROLL_SPEED = 70.0f;
static const float GUN_BLINK = 1.0f / 7.0f;
static const float ALIEN_FIRE_LOCKOUT = 1.7f;
static const float DEATH_DELAY = 1.0f;
static const float EXPLOSION_FRAME_TIME = 0.045f;
static const float INTRO_PAGE_TIME = 3.0f;

static const Color GOLD_ROWS[8] = {
    {252, 140, 0, 255}, {252, 196, 0, 255}, {252, 220, 0, 255},
    {252, 252, 0, 255}, {252, 252, 0, 255}, {252, 220, 0, 255},
    {252, 180, 0, 255}, {252, 140, 0, 255},
};

typedef enum { STATE_INTRO, STATE_TITLE, STATE_PLAY, STATE_SCORES, STATE_ENTRY } State;

typedef struct {
    char name[HS_NAME_MAX + 1];
    uint32_t score;
} HighScore;

typedef struct {
    float x, y;
} Bolt;

typedef struct {
    float x, y, vx, drift_t, fire_t;
} Alien;

typedef struct {
    float x, y, t;
} Boom;

typedef struct {
    State state;
    uint8_t map[COLS * MAP_ROWS];
    float scroll, hero_x, hero_y;
    int shields;
    uint32_t score;
    uint8_t intro_page;
    float intro_t;
    HighScore highs[HS_LEN];
    int entry_slot;
    char entry_text[HS_NAME_MAX + 1];
    Bolt hero_bolts[MAX_BOLTS];
    int hero_bolt_count;
    Alien aliens[MAX_ALIENS];
    int alien_count;
    Bolt alien_bolts[MAX_BOLTS];
    int alien_bolt_count;
    Boom booms[MAX_BOOMS];
    int boom_count;
    float spawn_t, blink_t;
    bool blink;
    float dying;
    uint64_t rng;
} Game;

typedef struct {
    Texture2D title, hud[2], hero[2], alien[2], boom[5];
    Texture2D missile, trail_up, trail_dn, stars[2], earth, digit[10];
    Texture2D font, panel_noise;
} Assets;

typedef enum { TRACK_NONE, TRACK_INTRO, TRACK_MAIN, TRACK_END } Track;

typedef struct {
    Sound laser, explode;
    Music intro, main, end;
    Track track;
    bool enabled;
} Audio;

typedef struct {
    int width, height;
    State state;
    bool audio;
    bool grid;
    int gap;
    int shields;
    int seed;
    int frames;
    const char *shot;
    const char *assets;
} Options;

static Game game;
static Assets gfx;
static Audio audio;
static char asset_root[1024] = "assets";
static RenderTexture2D target;
static Shader grid_shader;
static int loc_res, loc_origin, loc_cell, loc_content, loc_rgb, loc_b1, loc_b2, loc_gain;
static bool opt_grid = true;
static int opt_gap = 1;
static bool opt_grid_enabled(void);
static int opt_grid_gap(void);

static float clampf(float v, float lo, float hi) {
    return v < lo ? lo : (v > hi ? hi : v);
}
static int mini(int a, int b) { return a < b ? a : b; }

static uint64_t mix64(uint64_t z) {
    z = (z ^ (z >> 30)) * UINT64_C(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)) * UINT64_C(0x94d049bb133111eb);
    return z ^ (z >> 31);
}
static float game_rand(Game *g) {
    g->rng = mix64(g->rng);
    return (float)((g->rng >> 40) & 0xffffff) / 16777216.0f;
}
static float game_range(Game *g, float lo, float hi) {
    return lo + (hi - lo) * game_rand(g);
}

static bool inside_round(int px, int py, int x, int y, int w, int h, int r) {
    float fx = (float)px + 0.5f, fy = (float)py + 0.5f;
    float x0 = (float)x, y0 = (float)y;
    float x1 = (float)(x + w - 1), y1 = (float)(y + h - 1);
    float rr = (float)r;
    float qx = clampf(fx, x0 + rr, x1 - rr);
    float qy = clampf(fy, y0 + rr, y1 - rr);
    return (fx - qx) * (fx - qx) + (fy - qy) * (fy - qy) <= rr * rr;
}
static int panel_ring(int px, int py, int x, int y, int w, int h, int r) {
    if (!inside_round(px, py, x, y, w, h, r)) return -1;
    for (int i = 1; i <= 3; i++) {
        if (!inside_round(px, py, x + i, y + i, w - 2 * i, h - 2 * i, (r - i) > 0 ? r - i : 0))
            return i - 1;
    }
    return 3;
}
static Color gray(int v) {
    return (Color){(unsigned char)v, (unsigned char)v, (unsigned char)v, 255};
}
static Color edge_color(int px, int py, int x, int y, int w, int h,
                        Color top, Color left, Color bottom, Color right) {
    int dt = py - y, dl = px - x, db = (y + h - 1) - py, dr = (x + w - 1) - px;
    int m = dt;
    if (dl < m) m = dl;
    if (db < m) m = db;
    if (dr < m) m = dr;
    if (m == dt) return top;
    if (m == dl) return left;
    if (m == db) return bottom;
    return right;
}
static void fill_round(int x, int y, int w, int h, int r, Color color) {
    for (int py = y; py < y + h; py++) {
        int first = -1, last = 0;
        for (int px = x; px < x + w; px++) {
            if (inside_round(px, py, x, y, w, h, r)) {
                if (first < 0) first = px;
                last = px;
            }
        }
        if (first >= 0) DrawRectangle(first, py, last - first + 1, 1, color);
    }
}

static void asset_path(char *out, size_t n, const char *rel) {
    snprintf(out, n, "%s/%s", asset_root, rel);
}
static Texture2D load_tex(const char *rel) {
    char path[1200];
    asset_path(path, sizeof path, rel);
    Texture2D t = LoadTexture(path);
    if (t.id == 0) fprintf(stderr, "asset missing: %s\n", path);
    SetTextureFilter(t, TEXTURE_FILTER_POINT);
    return t;
}
static Image load_img(const char *rel) {
    char path[1200];
    asset_path(path, sizeof path, rel);
    Image im = LoadImage(path);
    if (im.data == NULL) fprintf(stderr, "image missing: %s\n", path);
    return im;
}

static void load_assets(void) {
    gfx.title = load_tex("gfx/qb64/title.png");
    gfx.hud[0] = load_tex("gfx/qb64/hud0.png");
    gfx.hud[1] = load_tex("gfx/qb64/hud1.png");
    gfx.hero[0] = load_tex("gfx/qb64/hero0.png");
    gfx.hero[1] = load_tex("gfx/qb64/hero1.png");
    gfx.alien[0] = load_tex("gfx/qb64/alien0.png");
    gfx.alien[1] = load_tex("gfx/qb64/alien1.png");
    for (int i = 0; i < 5; i++) {
        char rel[64];
        snprintf(rel, sizeof rel, "gfx/qb64/explosion%d.png", i);
        gfx.boom[i] = load_tex(rel);
    }
    gfx.missile = load_tex("gfx/qb64/missile.png");
    gfx.trail_up = load_tex("gfx/qb64/missiletrailup.png");
    gfx.trail_dn = load_tex("gfx/qb64/missiletraildn.png");
    gfx.stars[0] = load_tex("gfx/qb64/stars1.png");
    gfx.stars[1] = load_tex("gfx/qb64/stars2.png");
    gfx.earth = load_tex("gfx/qb64/earth.png");
    for (int i = 0; i < 10; i++) {
        char rel[64];
        snprintf(rel, sizeof rel, "gfx/qb64/%d.png", i);
        gfx.digit[i] = load_tex(rel);
    }

    /* 16x8 glyph atlas from the same 128x8 binary the Rust build uses. */
    unsigned char font_bytes[128 * 8];
    char font_path[1200];
    asset_path(font_path, sizeof font_path, "font/ocra8.bin");
    FILE *fp = fopen(font_path, "rb");
    if (!fp) {
        fprintf(stderr, "font missing: %s\n", font_path);
        memset(font_bytes, 0, sizeof font_bytes);
    } else {
        fread(font_bytes, 1, sizeof font_bytes, fp);
        fclose(fp);
    }
    Image atlas = GenImageColor(128, 64, BLANK);
    for (int code = 0; code < 128; code++) {
        for (int row = 0; row < 8; row++) {
            unsigned bits = font_bytes[code * 8 + row];
            for (int col = 0; col < 8; col++) {
                if (bits & (1u << col)) {
                    ImageDrawPixel(&atlas, (code % 16) * 8 + col,
                                   (code / 16) * 8 + row, WHITE);
                }
            }
        }
    }
    gfx.font = LoadTextureFromImage(atlas);
    UnloadImage(atlas);
    SetTextureFilter(gfx.font, TEXTURE_FILTER_POINT);

    /* The red panel field is sampled from the exact blank title patch. */
    Image patch = load_img("gfx/qb64/panel-red.png");
    Image noise = GenImageColor(320, 160, BLACK);
    uint64_t seed = UINT64_C(0x5EED1994);
    for (int y = 0; y < 160; y++) {
        for (int x = 0; x < 320; x++) {
            seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17;
            int sx = (int)(seed % (uint64_t)patch.width);
            seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17;
            int sy = (int)(seed % (uint64_t)patch.height);
            ImageDrawPixel(&noise, x, y, GetImageColor(patch, sx, sy));
        }
    }
    gfx.panel_noise = LoadTextureFromImage(noise);
    SetTextureFilter(gfx.panel_noise, TEXTURE_FILTER_POINT);
    UnloadImage(patch);
    UnloadImage(noise);
}

static void scores_path(char *out, size_t n) {
    const char *dir = GetApplicationDirectory();
    if (!dir || !*dir) dir = ".";
    snprintf(out, n, "%s%sAAHSCORE.DAT", dir,
             (dir[strlen(dir) - 1] == '/' || dir[strlen(dir) - 1] == '\\') ? "" : "/");
}
static void default_scores(HighScore out[HS_LEN]) {
    static const char *names[HS_LEN] = {
        "George Washington", "John Adams", "Thomas Jefferson",
        "James Madison", "James Monroe", "John Quincy Adams",
        "Andrew Jackson", "Martin Van Buren", "William H. Harrison",
        "John Tyler",
    };
    for (int i = 0; i < HS_LEN; i++) {
        snprintf(out[i].name, sizeof out[i].name, "%s", names[i]);
        out[i].score = (uint32_t)(100 - 10 * i);
    }
}
static void load_scores(Game *g) {
    char path[1200];
    scores_path(path, sizeof path);
    FILE *fp = fopen(path, "r");
    if (!fp) { default_scores(g->highs); return; }
    HighScore tmp[HS_LEN];
    char line[256];
    int n = 0;
    while (n < HS_LEN && fgets(line, sizeof line, fp)) {
        if (strlen(line) < 21) { fclose(fp); default_scores(g->highs); return; }
        memcpy(tmp[n].name, line, HS_NAME_MAX);
        tmp[n].name[HS_NAME_MAX] = 0;
        for (int i = HS_NAME_MAX - 1; i >= 0 && (tmp[n].name[i] == ' ' || tmp[n].name[i] == '\t'); i--)
            tmp[n].name[i] = 0;
        tmp[n].score = (uint32_t)strtoul(line + HS_NAME_MAX, NULL, 10);
        n++;
    }
    fclose(fp);
    if (n != HS_LEN) { default_scores(g->highs); return; }
    memcpy(g->highs, tmp, sizeof tmp);
}
static void save_scores(const Game *g) {
    char path[1200];
    scores_path(path, sizeof path);
    FILE *fp = fopen(path, "w");
    if (!fp) return;
    for (int i = 0; i < HS_LEN; i++) fprintf(fp, "%-20s %u\n", g->highs[i].name, g->highs[i].score);
    fclose(fp);
}

static void seed_map(Game *g) {
    uint64_t rng = g->rng;
    for (int i = 0; i < COLS * MAP_ROWS; i++) {
        rng = mix64(rng);
        float r = (float)((rng >> 40) & 0xffffff) / 16777216.0f;
        g->map[i] = r < 0.02f ? 2 : (r < 0.30f ? 1 : 0);
    }
    g->rng = rng;
}
static void game_start(Game *g) {
    g->hero_x = W / 2.0f;
    g->hero_y = 85.0f;
    g->shields = 5;
    g->score = 0;
    g->hero_bolt_count = 0;
    g->alien_count = 0;
    g->alien_bolt_count = 0;
    g->boom_count = 0;
    g->scroll = 0.0f;
    g->spawn_t = 1.2f;
    g->dying = 0.0f;
    seed_map(g);
    g->state = STATE_PLAY;
}
static bool qualifies(const Game *g) {
    return g->score > g->highs[HS_LEN - 1].score;
}
static void begin_entry(Game *g) {
    int pos = HS_LEN - 1;
    for (int i = 0; i < HS_LEN; i++) {
        if (g->score > g->highs[i].score) { pos = i; break; }
    }
    for (int i = HS_LEN - 1; i > pos; i--) g->highs[i] = g->highs[i - 1];
    memset(g->highs[pos].name, 0, sizeof g->highs[pos].name);
    g->highs[pos].score = g->score;
    g->entry_slot = pos;
    g->entry_text[0] = 0;
    g->state = STATE_ENTRY;
}
static void game_new(Game *g, int seed) {
    memset(g, 0, sizeof *g);
    g->state = STATE_INTRO;
    g->hero_x = W / 2.0f;
    g->hero_y = 85.0f;
    g->shields = 5;
    g->spawn_t = 1.2f;
    g->rng = ((uint64_t)seed) | 1;
    load_scores(g);
    seed_map(g);
}
static void explode(Game *g, float x, float y) {
    if (g->boom_count < MAX_BOOMS) g->booms[g->boom_count++] = (Boom){x, y, 0.0f};
}
static void step_background(Game *g, float dt) {
    g->scroll = fmodf(g->scroll + SCROLL_SPEED * dt, TILE * MAP_ROWS);
}
static void step_booms(Game *g, float dt) {
    for (int i = 0; i < g->boom_count; i++) g->booms[i].t += dt;
    int w = 0;
    for (int i = 0; i < g->boom_count; i++) {
        if ((int)(g->booms[i].t / EXPLOSION_FRAME_TIME) < 5) g->booms[w++] = g->booms[i];
    }
    g->boom_count = w;
}

static void audio_music(Audio *a, Track want) {
    if (!a->enabled || a->track == want) return;
    Music *old = a->track == TRACK_INTRO ? &a->intro : a->track == TRACK_MAIN ? &a->main : a->track == TRACK_END ? &a->end : NULL;
    if (old) StopMusicStream(*old);
    Music *next = want == TRACK_INTRO ? &a->intro : want == TRACK_MAIN ? &a->main : want == TRACK_END ? &a->end : NULL;
    if (next) PlayMusicStream(*next);
    a->track = want;
}
static void audio_init(Audio *a, bool enabled) {
    memset(a, 0, sizeof *a);
    a->enabled = enabled;
    a->track = TRACK_NONE;
    if (!enabled) return;
    InitAudioDevice();
    if (!IsAudioDeviceReady()) { a->enabled = false; return; }
    char p[1200];
    asset_path(p, sizeof p, "audio/sfx/laser.wav"); a->laser = LoadSound(p);
    asset_path(p, sizeof p, "audio/sfx/explode.wav"); a->explode = LoadSound(p);
    asset_path(p, sizeof p, "audio/music/alienintro.ogg"); a->intro = LoadMusicStream(p);
    asset_path(p, sizeof p, "audio/music/alienmain.ogg"); a->main = LoadMusicStream(p);
    asset_path(p, sizeof p, "audio/music/alienend.ogg"); a->end = LoadMusicStream(p);
    SetMusicVolume(a->intro, 0.55f);
    SetMusicVolume(a->main, 0.55f);
    SetMusicVolume(a->end, 0.55f);
}
static void audio_update(Audio *a, State s) {
    if (!a->enabled) return;
    Track want = s == STATE_INTRO ? TRACK_NONE : s == STATE_TITLE ? TRACK_INTRO : s == STATE_PLAY ? TRACK_MAIN : TRACK_END;
    audio_music(a, want);
    if (a->track == TRACK_INTRO) UpdateMusicStream(a->intro);
    else if (a->track == TRACK_MAIN) UpdateMusicStream(a->main);
    else if (a->track == TRACK_END) UpdateMusicStream(a->end);
}
static void audio_laser(Audio *a) { if (a->enabled) PlaySound(a->laser); }
static void audio_boom(Audio *a) { if (a->enabled) PlaySound(a->explode); }

static void update_play(Game *g, float dt) {
    if (g->dying > 0.0f) {
        g->dying -= dt;
        step_background(g, dt);
        step_booms(g, dt);
        if (g->dying <= 0.0f) {
            if (qualifies(g)) begin_entry(g);
            else g->state = STATE_TITLE;
        }
        return;
    }
    float dx = 0.0f, dy = 0.0f;
    if (IsKeyDown(KEY_A) || IsKeyDown(KEY_LEFT)) dx -= 1.0f;
    if (IsKeyDown(KEY_D) || IsKeyDown(KEY_RIGHT)) dx += 1.0f;
    if (IsKeyDown(KEY_W) || IsKeyDown(KEY_UP)) dy -= 1.0f;
    if (IsKeyDown(KEY_S) || IsKeyDown(KEY_DOWN)) dy += 1.0f;
    g->hero_x = clampf(g->hero_x + dx * HERO_SPEED * dt, 17.0f, W - 17.0f);
    g->hero_y = clampf(g->hero_y + dy * HERO_SPEED * dt, 17.0f, 154.0f);

    bool fire = IsKeyPressed(KEY_SPACE) || IsKeyPressed(KEY_LEFT_CONTROL) ||
                IsKeyPressed(KEY_LEFT_ALT) || IsMouseButtonPressed(MOUSE_BUTTON_LEFT);
    if (fire && g->hero_bolt_count + 2 <= MAX_BOLTS) {
        g->hero_bolts[g->hero_bolt_count++] = (Bolt){g->hero_x - 12.0f, g->hero_y - 4.0f};
        g->hero_bolts[g->hero_bolt_count++] = (Bolt){g->hero_x + 11.0f, g->hero_y - 4.0f};
        audio_laser(&audio);
    }
    step_background(g, dt);
    for (int i = 0; i < g->hero_bolt_count; i++) g->hero_bolts[i].y -= HERO_BOLT_SPEED * dt;
    int w = 0;
    for (int i = 0; i < g->hero_bolt_count; i++)
        if (g->hero_bolts[i].y > -16.0f) g->hero_bolts[w++] = g->hero_bolts[i];
    g->hero_bolt_count = w;

    g->spawn_t -= dt;
    if (g->spawn_t <= 0.0f) {
        if (g->alien_count < MAX_ALIENS) {
            Alien a;
            a.x = game_range(g, 16.0f, W - 16.0f);
            a.vx = game_range(g, -1.0f, 1.0f) * ALIEN_DRIFT;
            a.fire_t = game_range(g, 0.8f, 1.8f);
            a.drift_t = game_range(g, 0.6f, 1.0f);
            a.y = -16.0f;
            g->aliens[g->alien_count++] = a;
        }
        g->spawn_t = game_range(g, 1.1f, 2.3f);
    }
    for (int i = 0; i < g->alien_count; i++) {
        Alien *a = &g->aliens[i];
        if (a->drift_t <= dt) {
            a->vx = game_range(g, -1.0f, 1.0f) * ALIEN_DRIFT;
            a->drift_t = game_range(g, 0.6f, 2.0f);
        } else a->drift_t -= dt;
        a->x = clampf(a->x + a->vx * dt, 16.0f, W - 16.0f);
        a->y += ALIEN_FALL * dt;
        if (a->y > PLAY_H + 16.0f) a->y = -16.0f;
        a->fire_t -= dt;
    }
    float hx = g->hero_x;
    int fired = 0;
    for (int i = 0; i < g->alien_count; i++) {
        Alien *a = &g->aliens[i];
        if (a->fire_t <= 0.0f && a->y > -8.0f && a->y < PLAY_H) {
            float chance = fabsf(a->x - hx) < 20.0f ? 0.3f : 0.15f;
            float roll = game_rand(g);
            a->fire_t = ALIEN_FIRE_LOCKOUT;
            if (roll < chance && g->alien_bolt_count + 2 <= MAX_BOLTS) {
                g->alien_bolts[g->alien_bolt_count++] = (Bolt){a->x - 11.0f, a->y + 3.0f};
                g->alien_bolts[g->alien_bolt_count++] = (Bolt){a->x + 10.0f, a->y + 3.0f};
                fired = 1;
            }
        }
    }
    if (fired) audio_laser(&audio);
    for (int i = 0; i < g->alien_bolt_count; i++) g->alien_bolts[i].y += ALIEN_BOLT_SPEED * dt;
    w = 0;
    for (int i = 0; i < g->alien_bolt_count; i++)
        if (g->alien_bolts[i].y < PLAY_H + 16.0f) g->alien_bolts[w++] = g->alien_bolts[i];
    g->alien_bolt_count = w;

    bool dead[MAX_ALIENS] = {false};
    for (int i = 0; i < g->alien_count; i++) {
        for (int b = 0; b < g->hero_bolt_count; b++) {
            if (fabsf(g->aliens[i].x - g->hero_bolts[b].x) < 16.0f &&
                fabsf(g->aliens[i].y - g->hero_bolts[b].y) < 15.0f) {
                dead[i] = true;
                break;
            }
        }
    }
    for (int i = g->alien_count - 1; i >= 0; i--) {
        if (!dead[i]) continue;
        Alien a = g->aliens[i];
        g->aliens[i] = g->aliens[--g->alien_count];
        explode(g, a.x, a.y);
        g->score += 10;
        audio_boom(&audio);
        w = 0;
        for (int b = 0; b < g->hero_bolt_count; b++) {
            if (!(fabsf(a.x - g->hero_bolts[b].x) < 16.0f &&
                  fabsf(a.y - g->hero_bolts[b].y) < 15.0f))
                g->hero_bolts[w++] = g->hero_bolts[b];
        }
        g->hero_bolt_count = w;
    }
    bool hit = false;
    w = 0;
    for (int b = 0; b < g->alien_bolt_count; b++) {
        if (fabsf(g->alien_bolts[b].x - g->hero_x) < 16.0f &&
            fabsf(g->alien_bolts[b].y - g->hero_y) < 15.0f) hit = true;
        else g->alien_bolts[w++] = g->alien_bolts[b];
    }
    g->alien_bolt_count = w;
    if (hit) {
        g->shields--;
        if (g->shields <= 0) {
            g->shields = 0;
            g->dying = DEATH_DELAY;
            explode(g, g->hero_x, g->hero_y);
            audio_boom(&audio);
        }
    }
    for (int i = 0; i < g->alien_count; i++) {
        if (fabsf(g->aliens[i].x - g->hero_x) < 18.0f &&
            fabsf(g->aliens[i].y - g->hero_y) < 16.0f) {
            Alien a = g->aliens[i];
            g->aliens[i] = g->aliens[--g->alien_count];
            explode(g, a.x, a.y);
            explode(g, g->hero_x, g->hero_y);
            g->shields = 0;
            g->dying = DEATH_DELAY;
            audio_boom(&audio);
            break;
        }
    }
    step_booms(g, dt);
}

static void game_update(Game *g, float dt) {
    g->blink_t += dt;
    if (g->blink_t >= GUN_BLINK) { g->blink_t = 0.0f; g->blink = !g->blink; }
    switch (g->state) {
        case STATE_INTRO:
            g->intro_t += dt;
            if (IsKeyPressed(KEY_SPACE) || IsKeyPressed(KEY_ENTER) || g->intro_t >= INTRO_PAGE_TIME) {
                g->intro_t = 0.0f;
                g->intro_page++;
                if (g->intro_page > 1) g->state = STATE_TITLE;
            }
            break;
        case STATE_TITLE:
            if (IsKeyPressed(KEY_SPACE) || IsKeyPressed(KEY_ENTER) || IsKeyPressed(KEY_K)) game_start(g);
            else if (IsKeyPressed(KEY_H)) g->state = STATE_SCORES;
            break;
        case STATE_SCORES:
            if (GetKeyPressed() != 0) g->state = STATE_TITLE;
            break;
        case STATE_ENTRY: {
            int ch;
            if (IsKeyPressed(KEY_ENTER)) {
                snprintf(g->highs[g->entry_slot].name, sizeof g->highs[g->entry_slot].name, "%s", g->entry_text);
                save_scores(g);
                g->state = STATE_TITLE;
            } else {
                while ((ch = GetCharPressed()) != 0) {
                    size_t len = strlen(g->entry_text);
                    if (ch >= 32 && ch < 127 && len < HS_NAME_MAX) {
                        g->entry_text[len] = (char)ch;
                        g->entry_text[len + 1] = 0;
                    }
                }
                if (IsKeyPressed(KEY_BACKSPACE)) {
                    size_t len = strlen(g->entry_text);
                    if (len) g->entry_text[len - 1] = 0;
                }
            }
            break;
        }
        case STATE_PLAY: update_play(g, dt); break;
    }
}

static void draw_tex(Texture2D t, float x, float y) {
    DrawTexture(t, (int)lrintf(x), (int)lrintf(y), WHITE);
}
static void draw_tex_centered(Texture2D t, float x, float y) {
    DrawTexture(t, (int)lrintf(x - (float)t.width / 2.0f), (int)lrintf(y - (float)t.height / 2.0f), WHITE);
}
static void glyph(char ch, float x, float y) {
    int code = (unsigned char)ch;
    if (code >= 128) return;
    float gx = (float)((code % 16) * 8);
    float gy = (float)((code / 16) * 8);
    Rectangle src = {gx, gy, 8, 8};
    Rectangle dst = {x + 2.0f, y + 2.0f, 8, 8};
    DrawTexturePro(gfx.font, src, dst, (Vector2){0, 0}, 0.0f, BLACK);
    for (int row = 0; row < 8; row++) {
        src = (Rectangle){gx, gy + (float)row, 8, 1};
        for (int dx = 0; dx < 2; dx++) {
            dst = (Rectangle){x + (float)dx, y + (float)row, 8, 1};
            DrawTexturePro(gfx.font, src, dst, (Vector2){0, 0}, 0.0f, GOLD_ROWS[row]);
        }
    }
}
static void text8(const char *text, float x, float y) {
    for (size_t i = 0; text[i]; i++) glyph(text[i], x + 8.0f * (float)i, y);
}
static void text8_center(const char *text, float y) {
    float cells = (float)strlen(text);
    text8(text, floorf((W - cells * 8.0f) * 0.5f), y);
}
static void panel(float x, float y, float w, float h) {
    int ix = (int)lrintf(x), iy = (int)lrintf(y), iw = (int)lrintf(w), ih = (int)lrintf(h);
    if (iw < 12 || ih < 12) return;
    int r = 3;
    fill_round(ix + 2, iy + 3, iw, ih, r, BLACK);
    Rectangle src = {0, 0, (float)(iw - 6), (float)(ih - 6)};
    Rectangle dst = {(float)(ix + 3), (float)(iy + 3), (float)(iw - 6), (float)(ih - 6)};
    DrawTexturePro(gfx.panel_noise, src, dst, (Vector2){0, 0}, 0.0f, WHITE);
    for (int py = iy; py < iy + ih; py++) {
        for (int px = ix; px < ix + iw; px++) {
            int ring = panel_ring(px, py, ix, iy, iw, ih, r);
            if (ring < 0 || ring == 3) continue;
            Color c;
            if (ring == 0) c = edge_color(px, py, ix, iy, iw, ih, gray(236), gray(236), gray(236), gray(216));
            else if (ring == 1) c = edge_color(px, py, ix + 1, iy + 1, iw - 2, ih - 2, gray(184), gray(200), gray(184), gray(168));
            else c = edge_color(px, py, ix + 2, iy + 2, iw - 4, ih - 4, gray(168), gray(168), gray(132), gray(132));
            DrawRectangle(px, py, 1, 1, c);
        }
    }
    const int dith[12][3] = {
        {ix + 1, iy + 1, 100}, {ix + 2, iy + 1, 152}, {ix + 1, iy + 2, 152},
        {ix + iw - 2, iy + 1, 100}, {ix + iw - 3, iy + 1, 152}, {ix + iw - 2, iy + 2, 152},
        {ix + iw - 2, iy + ih - 2, 60}, {ix + iw - 3, iy + ih - 2, 116}, {ix + iw - 2, iy + ih - 3, 116},
        {ix + 1, iy + ih - 2, 60}, {ix + 2, iy + ih - 2, 116}, {ix + 1, iy + ih - 3, 116},
    };
    for (int i = 0; i < 12; i++) DrawRectangle(dith[i][0], dith[i][1], 1, 1, gray(dith[i][2]));
}
static void panel_lines_pad(const char **lines, int count, float top, float pad) {
    int max_cells = 0;
    for (int i = 0; i < count; i++) {
        int n = (int)strlen(lines[i]);
        if (n > max_cells) max_cells = n;
    }
    float content_w = (float)max_cells * 8.0f + 2.0f * pad;
    float content_h = (float)count * 10.0f - 2.0f + 2.0f * pad;
    float w = content_w + 6.0f, h = content_h + 6.0f;
    float x = floorf((W - w) * 0.5f);
    panel(x, top, w, h);
    for (int i = 0; i < count; i++) {
        float cells = (float)strlen(lines[i]);
        float tx = x + 3.0f + pad + floorf((content_w - 2.0f * pad - cells * 8.0f) * 0.5f);
        text8(lines[i], tx, top + 3.0f + pad + 10.0f * (float)i);
    }
}

static void draw_intro(const Game *g) {
    if (g->intro_page == 0) {
        const char *lines[] = {"Coriolis Group Books", "Presents"};
        panel_lines_pad(lines, 2, 56.0f, 8.0f);
    } else {
        const char *lines[] = {"A", "Dave Roberts", "Production"};
        panel_lines_pad(lines, 3, 48.0f, 8.0f);
    }
}
static void draw_high_scores(const Game *g, bool entry) {
    panel(21.0f, 5.0f, 270.0f, 144.0f);
    text8_center("*** High Scores ***", 16.0f);
    for (int i = 0; i < HS_LEN; i++) {
        char name[HS_NAME_MAX + 1];
        if (entry && i == g->entry_slot) {
            const char *cursor = ((int)(GetTime() * 2.0) % 2 == 0) ? "_" : " ";
            snprintf(name, sizeof name, "%.19s%s", g->entry_text, cursor);
        } else snprintf(name, sizeof name, "%s", g->highs[i].name);
        name[HS_NAME_MAX] = 0;
        float y = 40.0f + 10.0f * (float)i;
        char rank[8], score[16];
        snprintf(rank, sizeof rank, "%2d.", i + 1);
        snprintf(score, sizeof score, "%u", g->highs[i].score);
        text8(rank, 32.0f, y);
        text8(name, 64.0f, y);
        text8(score, 240.0f + (float)(5 - (int)strlen(score)) * 8.0f, y);
    }
    if (entry) {
        const char *lines[] = {"TYPE NAME - ENTER TO SAVE"};
        panel_lines_pad(lines, 1, 168.0f, 6.0f);
    } else {
        const char *lines[] = {"Press Any Key"};
        panel_lines_pad(lines, 1, 168.0f, 6.0f);
    }
}
static void draw_starfield(const Game *g) {
    int base = (int)floorf(g->scroll / TILE);
    float off = g->scroll - (float)base * TILE;
    for (int row = -1; row <= (int)ceilf(PLAY_H / TILE); row++) {
        for (int col = 0; col < COLS; col++) {
            int mi = (base + row) % MAP_ROWS;
            if (mi < 0) mi += MAP_ROWS;
            int cell = g->map[mi * COLS + col];
            Texture2D t = cell == 1 ? gfx.stars[1] : cell == 2 ? gfx.earth : gfx.stars[0];
            float y = (float)row * TILE + off;
            if (y > -TILE && y < PLAY_H) draw_tex(t, (float)col * TILE, y);
        }
    }
}
static void draw_play(const Game *g) {
    for (int i = 0; i < g->hero_bolt_count; i++) {
        draw_tex_centered(gfx.trail_up, g->hero_bolts[i].x, g->hero_bolts[i].y + 4.0f);
        draw_tex_centered(gfx.missile, g->hero_bolts[i].x, g->hero_bolts[i].y);
    }
    for (int i = 0; i < g->alien_bolt_count; i++) {
        draw_tex_centered(gfx.trail_dn, g->alien_bolts[i].x, g->alien_bolts[i].y - 4.0f);
        draw_tex_centered(gfx.missile, g->alien_bolts[i].x, g->alien_bolts[i].y);
    }
    for (int i = 0; i < g->alien_count; i++)
        draw_tex_centered(gfx.alien[g->blink], g->aliens[i].x, g->aliens[i].y);
    if (g->dying <= 0.0f) draw_tex_centered(gfx.hero[g->blink], g->hero_x, g->hero_y);
    for (int i = 0; i < g->boom_count; i++) {
        int frame = (int)(g->booms[i].t / EXPLOSION_FRAME_TIME);
        if (frame > 4) frame = 4;
        draw_tex_centered(gfx.boom[frame], g->booms[i].x, g->booms[i].y);
    }
}
static void draw_hud(const Game *g) {
    draw_tex(gfx.hud[g->blink], 0, PLAY_H);
    DrawRectangle(96, 180, 40, 10, (Color){255, 19, 0, 255});
    if (g->shields > 0)
        DrawRectangle(96, 180, (int)(40.0f * (float)g->shields / 5.0f), 10,
                      (Color){163, 255, 0, 255});
    uint32_t score = g->score > 999999 ? 999999 : g->score;
    for (int i = 0; i < 6; i++) {
        int div = 1;
        for (int k = 0; k < 5 - i; k++) div *= 10;
        int d = (int)((score / (uint32_t)div) % 10);
        draw_tex(gfx.digit[d], 237.0f + (float)i * 8.0f, 182.0f);
    }
}

static void game_draw(const Game *g) {
    switch (g->state) {
        case STATE_INTRO: draw_intro(g); break;
        case STATE_TITLE:
            draw_tex(gfx.title, 0, 0);
            {
                const char *lines[] = {"Space: To Play    H: For High Scores"};
                panel_lines_pad(lines, 1, 176.0f, 3.0f);
            }
            break;
        case STATE_PLAY: draw_starfield(g); draw_play(g); draw_hud(g); break;
        case STATE_SCORES: draw_high_scores(g, false); break;
        case STATE_ENTRY: draw_high_scores(g, true); break;
    }
}

static const char *VS =
    "#version 330\n"
    "in vec3 vertexPosition;\n"
    "in vec2 vertexTexCoord;\n"
    "in vec4 vertexColor;\n"
    "out vec2 fragTexCoord;\n"
    "out vec4 fragColor;\n"
    "uniform mat4 mvp;\n"
    "void main(){ fragTexCoord=vertexTexCoord; fragColor=vertexColor; gl_Position=mvp*vec4(vertexPosition,1.0); }\n";
static const char *FS =
    "#version 330\n"
    "in vec2 fragTexCoord;\n"
    "in vec4 fragColor;\n"
    "uniform sampler2D texture0;\n"
    "uniform vec4 colDiffuse;\n"
    "uniform vec2 uRes;\n"
    "uniform vec2 uOrigin;\n"
    "uniform int uCell;\n"
    "uniform int uContent;\n"
    "uniform int uRgb;\n"
    "uniform int uB1;\n"
    "uniform int uB2;\n"
    "uniform float uGain;\n"
    "out vec4 finalColor;\n"
    "void main(){\n"
    "  vec3 src=texture(texture0,fragTexCoord).rgb*colDiffuse.rgb*colDiffuse.a;\n"
    "  int px=int(floor(gl_FragCoord.x))-int(uOrigin.x);\n"
    "  int py=int(uRes.y)-1-int(floor(gl_FragCoord.y))-int(uOrigin.y);\n"
    "  int lx=px-(px/uCell)*uCell; int ly=py-(py/uCell)*uCell;\n"
    "  float mask=(lx<uContent && ly<uContent)?1.0:0.0;\n"
    "  vec3 sub=vec3(1.0);\n"
    "  if(uRgb==1){ sub.r=(lx<uB1)?1.0:0.72; sub.g=(lx>=uB1 && lx<uB2)?1.0:0.72; sub.b=(lx>=uB2)?1.0:0.72; }\n"
    "  vec3 boosted=src*uGain/(1.0+src*(uGain-1.0));\n"
    "  finalColor=vec4(boosted*sub*mask,1.0);\n"
    "}\n";

static void shader_init(void) {
    grid_shader = LoadShaderFromMemory(VS, FS);
    if (!IsShaderValid(grid_shader)) {
        fprintf(stderr, "grid shader failed\n");
        exit(1);
    }
    loc_res = GetShaderLocation(grid_shader, "uRes");
    loc_origin = GetShaderLocation(grid_shader, "uOrigin");
    loc_cell = GetShaderLocation(grid_shader, "uCell");
    loc_content = GetShaderLocation(grid_shader, "uContent");
    loc_rgb = GetShaderLocation(grid_shader, "uRgb");
    loc_b1 = GetShaderLocation(grid_shader, "uB1");
    loc_b2 = GetShaderLocation(grid_shader, "uB2");
    loc_gain = GetShaderLocation(grid_shader, "uGain");
}

static void present(void) {
    int sw = GetScreenWidth(), sh = GetScreenHeight();
    int scale = mini(sw / (int)W, sh / (int)H);
    if (scale < 1) scale = 1;
    int vw = (int)W * scale, vh = (int)H * scale;
    int ox = (sw - vw) / 2, oy = (sh - vh) / 2;
    Rectangle src = {0, 0, W, -H};
    Rectangle dst = {(float)ox, (float)oy, (float)vw, (float)vh};
    if (opt_grid_enabled()) {
        int gap = opt_grid_gap();
        if (gap > scale - 1) gap = scale - 1;
        if (gap < 1) gap = 1;
        int content = scale - gap;
        float gain = (float)(scale * scale) / (float)(content * content);
        int b1 = (int)lrintf((float)content / 3.0f);
        int b2 = (int)lrintf((float)content * 2.0f / 3.0f);
        if (b1 < 1) b1 = 1;
        if (b2 < b1) b2 = b1;
        if (b2 > content) b2 = content;
        int rgb = content >= 3;
        SetShaderValue(grid_shader, loc_res, (float[]){ (float)sw, (float)sh }, SHADER_UNIFORM_VEC2);
        SetShaderValue(grid_shader, loc_origin, (float[]){ (float)ox, (float)oy }, SHADER_UNIFORM_VEC2);
        SetShaderValue(grid_shader, loc_cell, &scale, SHADER_UNIFORM_INT);
        SetShaderValue(grid_shader, loc_content, &content, SHADER_UNIFORM_INT);
        SetShaderValue(grid_shader, loc_rgb, &rgb, SHADER_UNIFORM_INT);
        SetShaderValue(grid_shader, loc_b1, &b1, SHADER_UNIFORM_INT);
        SetShaderValue(grid_shader, loc_b2, &b2, SHADER_UNIFORM_INT);
        SetShaderValue(grid_shader, loc_gain, &gain, SHADER_UNIFORM_FLOAT);
        BeginShaderMode(grid_shader);
        DrawTexturePro(target.texture, src, dst, (Vector2){0, 0}, 0.0f, WHITE);
        EndShaderMode();
    } else {
        DrawTexturePro(target.texture, src, dst, (Vector2){0, 0}, 0.0f, WHITE);
    }
    const char *ver = "v" VERSION;
    int tw = MeasureText(ver, 16);
    DrawText(ver, sw - tw - 10, sh - 22, 16, (Color){191, 191, 204, 217});
}

static bool opt_grid_enabled(void) { return opt_grid; }
static int opt_grid_gap(void) { return opt_gap; }

static Options parse_opts(int argc, char **argv) {
    Options o;
    o.width = 1284;
    o.height = 804;
    o.state = STATE_INTRO;
    o.audio = true;
    o.grid = true;
    o.gap = 1;
    o.shields = 5;
    o.seed = 0x5eed1994;
    o.frames = -1;
    o.shot = NULL;
    o.assets = "assets";
    for (int i = 1; i < argc; i++) {
        const char *a = argv[i];
        if (!strcmp(a, "--no-grid")) { o.grid = false; continue; }
        if (!strcmp(a, "--no-audio")) { o.audio = false; continue; }
        if (!strcmp(a, "--state") && i + 1 < argc) {
            const char *s = argv[++i];
            o.state = !strcmp(s, "play") ? STATE_PLAY : !strcmp(s, "title") ? STATE_TITLE :
                      !strcmp(s, "scores") ? STATE_SCORES : !strcmp(s, "entry") ? STATE_ENTRY : STATE_INTRO;
            continue;
        }
        if (!strcmp(a, "--window") && i + 1 < argc) {
            sscanf(argv[++i], "%dx%d", &o.width, &o.height);
            continue;
        }
        if (!strcmp(a, "--frames") && i + 1 < argc) { o.frames = atoi(argv[++i]); continue; }
        if (!strcmp(a, "--shot") && i + 1 < argc) { o.shot = argv[++i]; continue; }
        if (!strcmp(a, "--shields") && i + 1 < argc) { o.shields = atoi(argv[++i]); continue; }
        if (!strcmp(a, "--gap") && i + 1 < argc) { o.gap = atoi(argv[++i]); continue; }
        if (!strcmp(a, "--seed") && i + 1 < argc) { o.seed = atoi(argv[++i]); continue; }
        if (!strcmp(a, "--assets") && i + 1 < argc) { o.assets = argv[++i]; continue; }
    }
    return o;
}

int main(int argc, char **argv) {
    Options o = parse_opts(argc, argv);
    opt_grid = o.grid;
    opt_gap = o.gap;
    snprintf(asset_root, sizeof asset_root, "%s", o.assets);
    SetConfigFlags(FLAG_WINDOW_RESIZABLE);
    InitWindow(o.width, o.height, "Alien Alley (C)");
    SetTargetFPS(60);
    target = LoadRenderTexture((int)W, (int)H);
    SetTextureFilter(target.texture, TEXTURE_FILTER_POINT);

    load_assets();
    audio_init(&audio, o.audio);
    shader_init();
    game_new(&game, o.seed);
    if (o.state == STATE_PLAY) game_start(&game);
    else if (o.state == STATE_TITLE) game.state = STATE_TITLE;
    else if (o.state == STATE_SCORES) game.state = STATE_SCORES;
    else if (o.state == STATE_ENTRY) { game.score = 120; begin_entry(&game); }
    game.shields = o.shields < 1 ? 1 : o.shields > 5 ? 5 : o.shields;

    int frame = 0;
    while (!WindowShouldClose()) {
        float dt = GetFrameTime();
        if (dt > 0.05f) dt = 0.05f;
        if (IsKeyPressed(KEY_ESCAPE)) { save_scores(&game); break; }
        if (game.state != STATE_ENTRY && IsKeyPressed(KEY_G)) opt_grid = !opt_grid;
        if (game.state != STATE_ENTRY && IsKeyPressed(KEY_LEFT_BRACKET)) {
            if (opt_gap > 1) opt_gap--;
        }
        if (game.state != STATE_ENTRY && IsKeyPressed(KEY_RIGHT_BRACKET)) {
            if (opt_gap < 3) opt_gap++;
        }
        game_update(&game, dt);
        audio_update(&audio, game.state);

        BeginDrawing();
        ClearBackground(BLACK);
        BeginTextureMode(target);
        ClearBackground(BLACK);
        game_draw(&game);
        EndTextureMode();
        ClearBackground(BLACK);
        present();
        EndDrawing();
        if (o.frames >= 0 && frame >= o.frames) {
            if (o.shot) {
                TakeScreenshot(o.shot);
                fprintf(stderr, "wrote %s\n", o.shot);
            }
            break;
        }
        frame++;
    }
    save_scores(&game);
    if (audio.enabled) {
        CloseAudioDevice();
    }
    UnloadRenderTexture(target);
    CloseWindow();
    return 0;
}
