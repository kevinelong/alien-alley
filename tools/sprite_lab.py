#!/usr/bin/env python3
"""Deterministic Alien Alley sprite lab.

Generates enemy variants from the original 32x31 ALIEN sprite and animated
powerup capsules, all constrained to the 1994 VGA palette and the game's
index-0 transparency convention.

Outputs per sprite:
  .png  RGBA, nearest palette colours, alpha preserved
  .pcx  8-bit paletted PCX, index 0 transparent

Also writes a manifest and a labelled contact sheet.
"""
from __future__ import annotations

import argparse
import json
import math
import random
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
ALIEN_SRC = ROOT / "assets/gfx/qb64/alien0.png"
PALETTE_JSON = ROOT / "assets/palette.json"
FONT_BIN = ROOT / "assets/font/ocra8.bin"
DEFAULT_OUT = ROOT / "assets/generated"
DEFAULT_SHEET = ROOT / "docs/images/sprite-lab-sheet.png"

# ---------------------------------------------------------------- palette ----
def load_palette():
    data = json.loads(PALETTE_JSON.read_text(encoding="utf-8"))
    pal = [tuple(c) for c in data["rgb6"]]
    if len(pal) < 256:
        pal += [(0, 0, 0)] * (256 - len(pal))
    return pal[:256]

PAL = load_palette()

def snap(rgb):
    """Nearest non-transparent VGA palette colour."""
    best = None
    best_d = 10**9
    for idx, p in enumerate(PAL[1:], 1):
        d = (p[0] - rgb[0]) ** 2 + (p[1] - rgb[1]) ** 2 + (p[2] - rgb[2]) ** 2
        if d < best_d:
            best_d, best = d, p
    return best

def hash01(x, y, seed):
    x, y, seed = int(x), int(y), int(seed)
    n = ((x + 1) * 374761393 + (y + 1) * 668265263 + (seed + 1) * 1442695041) & 0xFFFFFFFFFFFFFFFF
    n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFFFFFFFFFF
    return ((n ^ (n >> 16)) & 0xffff) / 65535.0

def ramp(*hexes):
    out = []
    for h in hexes:
        v = tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))
        out.append(snap(v))
    return out

GREEN = ramp("#101404", "#30440c", "#506c14", "#749820", "#a8c434", "#d4f05c")
CYAN = ramp("#001018", "#003040", "#006070", "#0090a0", "#40c8d8", "#b0f4f4")
RED = ramp("#200000", "#580808", "#901010", "#c82018", "#f05030", "#ffb070")
ORANGE = ramp("#201000", "#583000", "#905000", "#c87010", "#f0a020", "#ffd080")
VIOLET = ramp("#100818", "#281040", "#482070", "#7040a0", "#a070d0", "#e0c0ff")
BLUE = ramp("#000818", "#001840", "#003070", "#2050a0", "#5088d0", "#b0d8ff")
YELLOW = ramp("#201800", "#605000", "#a08000", "#d0b020", "#f0e040", "#fff4a0")
GOLD = ramp("#201400", "#604000", "#a07000", "#d0a010", "#f0d040", "#fff4b0")
METAL = ramp("#181818", "#404040", "#787878", "#a8a8a8", "#d8d8d8", "#f8f8f8")
WHITE = snap((248, 248, 248))
HOT = snap((255, 80, 48))
BLACK = (0, 0, 0)

# ---------------------------------------------------------------- font -------
FONT_BYTES = FONT_BIN.read_bytes()

def text(draw, s, x, y, scale=2, color=WHITE, shadow=None):
    if shadow:
        text(draw, s, x + scale, y + scale, scale, shadow)
    for i, ch in enumerate(s):
        code = ord(ch)
        if code > 127:
            continue
        gx = (code % 16) * 8
        gy = (code // 16) * 8
        for row in range(8):
            bits = FONT_BYTES[code * 8 + row]
            for col in range(8):
                if bits & (1 << col):
                    draw.rectangle([
                        x + (i * 8 + col) * scale,
                        y + row * scale,
                        x + (i * 8 + col + 1) * scale - 1,
                        y + (row + 1) * scale - 1,
                    ], fill=color)

def text_width(s, scale=2):
    return len(s) * 8 * scale

# ---------------------------------------------------------------- sprites ----
class Canvas:
    def __init__(self, w, h):
        self.w, self.h = w, h
        self.a = np.zeros((h, w, 4), dtype=np.uint8)

    def set(self, x, y, color, alpha=255):
        if 0 <= x < self.w and 0 <= y < self.h:
            self.a[y, x] = (*color, alpha)

    def get(self, x, y):
        if 0 <= x < self.w and 0 <= y < self.h:
            return tuple(self.a[y, x])
        return (0, 0, 0, 0)

    def rect(self, x, y, w, h, color):
        for yy in range(y, y + h):
            for xx in range(x, x + w):
                self.set(xx, yy, color)

    def outline_box(self, x, y, w, h, color):
        for xx in range(x, x + w):
            self.set(xx, y, color); self.set(xx, y + h - 1, color)
        for yy in range(y, y + h):
            self.set(x, yy, color); self.set(x + w - 1, yy, color)

    def hline(self, x0, x1, y, color):
        if x1 < x0: x0, x1 = x1, x0
        for x in range(x0, x1 + 1):
            self.set(x, y, color)

    def vline(self, x, y0, y1, color):
        if y1 < y0: y0, y1 = y1, y0
        for y in range(y0, y1 + 1):
            self.set(x, y, color)

    def image(self):
        return Image.fromarray(self.a, "RGBA")


def colorize_base(src, r, seed=0, stipple=0.18):
    """Recolour the original alien by luminance, with ordered static stipple."""
    arr = np.asarray(src.convert("RGBA")).copy()
    ys, xs = np.where(arr[:, :, 3] > 0)
    body = []
    for y, x in zip(ys, xs):
        R, G, B, A = map(int, arr[y, x])
        if G > R * 1.12 and G > B * 1.10:
            body.append(0.2126 * R + 0.7152 * G + 0.0722 * B)
    body.sort()
    if not body:
        body = [0]
    lo, hi = body[0], body[-1]
    out = np.zeros_like(arr)
    alpha = arr[:, :, 3] > 0
    for y, x in zip(ys, xs):
        R, G, B, A = map(int, arr[y, x])
        lum = 0.2126 * R + 0.7152 * G + 0.0722 * B
        if G > R * 1.12 and G > B * 1.10:
            t = (lum - lo) / max(1.0, hi - lo)
            # A little random static between adjacent VGA ramp steps. This is
            # the stippled blend the originals use; no anti-aliased grey.
            edge = False
            for dy in (-1, 0, 1):
                for dx in (-1, 0, 1):
                    yy, xx = y + dy, x + dx
                    if yy < 0 or xx < 0 or yy >= alpha.shape[0] or xx >= alpha.shape[1] or not alpha[yy, xx]:
                        edge = True
            # Keep the silhouette readable; texture the interior.
            local = stipple * (0.30 if edge else 1.0)
            d = (hash01(x, y, seed) - 0.5) * local
            t = min(1.0, max(0.0, t + d))
            idx = min(len(r) - 1, max(0, int(round(t * (len(r) - 1)))))
            col = r[idx]
        elif R > G * 1.18 and R > B * 1.10:
            col = HOT if lum > 90 else r[1]
        else:
            col = (WHITE if lum > 145 else (r[4] if lum > 70 else r[2]))
        out[y, x] = (*col, A)
    return Image.fromarray(out, "RGBA")


def scale_nearest(src, sx, sy):
    w = max(12, round(src.width * sx))
    return src.resize((w, src.height), Image.Resampling.NEAREST), w


def enemy(spec, seed, stipple=0.18):
    rnd = random.Random(seed + spec["id"] * 1009)
    base = Image.open(ALIEN_SRC).convert("RGBA")
    img, w = scale_nearest(base, spec["sx"], 1.0)
    recol = colorize_base(img, spec["ramp"], seed + spec["id"] * 17, stipple)
    c = Canvas(32, 31)
    x0 = (32 - w) // 2
    y0 = spec.get("drop", 0)
    src = np.asarray(recol)
    for y in range(src.shape[0]):
        for x in range(src.shape[1]):
            if src[y, x, 3]:
                c.set(x + x0, y + y0, tuple(src[y, x, :3]))

    # Armour bands: darken rows/columns inside the hull.
    if spec.get("armor"):
        for y in range(10, 22, 3):
            for x in range(3, 29):
                if c.get(x, y)[3] and (x + y) % 5 != 0:
                    c.set(x, y, spec["ramp"][1])
        for x in (12, 19):
            for y in range(8, 15):
                if c.get(x, y)[3]:
                    c.set(x, y, spec["ramp"][2])

    # Antennae above the shifted hull.
    if spec.get("antenna"):
        for side, ax in ((-1, 14), (1, 17)):
            top = 1 if spec.get("drop") else 0
            c.vline(ax, top, 5 + spec.get("drop", 0), spec["ramp"][1])
            c.set(ax, top, spec["ramp"][5])
            c.set(ax + side, top + 1, spec["ramp"][4])

    # Wingtip spikes.
    if spec.get("spikes"):
        for side in (0, 1):
            bx = 0 if side == 0 else 31
            for k in range(4):
                yy = 8 + k
                xx = bx + (k if side == 0 else -k)
                c.set(xx, yy, spec["ramp"][2])
                c.set(xx, yy + 1, spec["ramp"][1])
            c.set(bx, 7, spec["ramp"][5])

    # Side pods.
    if spec.get("pods"):
        for side in (0, 1):
            px = 1 if side == 0 else 23
            py = 15
            c.rect(px, py, 8, 8, spec["ramp"][1])
            c.rect(px + 1, py + 1, 6, 6, METAL[2])
            c.rect(px + 2, py + 2, 4, 4, spec["ramp"][3])
            for yy in range(py + 2, py + 6):
                for xx in range(px + 2, px + 6):
                    if hash01(xx, yy, seed + spec["id"]) < stipple:
                        c.set(xx, yy, spec["ramp"][2])
            c.set(px + 3, py + 3, spec["ramp"][5])
            c.set(px + 4, py + 4, spec["ramp"][4])
            for yy in range(py, py + 8):
                c.set(px + (0 if side == 0 else 7), yy, spec["ramp"][0])

    # Cannon pods at the lower wing edge.
    if spec.get("guns"):
        for gx in (6, 23):
            c.rect(gx, 15, 3, 4, spec["ramp"][0])
            c.rect(gx, 16, 2, 2, spec["ramp"][3])
            c.set(gx + 1, 19, HOT)

    # Seed-driven rivets/panels: the seed changes fine detail, not the class.
    for _ in range(6):
        x, y = rnd.randrange(4, 28), rnd.randrange(9, 22)
        if c.get(x, y)[3]:
            c.set(x, y, spec["ramp"][4] if rnd.random() < 0.45 else spec["ramp"][1])

    # Cockpit/core accent.
    if spec.get("cockpit"):
        cx, cy = 15, 22
        c.rect(cx - 1, cy, 4, 2, spec["ramp"][1])
        c.rect(cx, cy + 1, 2, 1, spec["ramp"][5])
        c.set(cx + 1, cy, WHITE)

    # Shield shell for Guardian: draw behind-ish dotted ellipse.
    if spec.get("shield"):
        cx, cy = 16, 16
        for k in range(40):
            a = 2 * math.pi * k / 40
            x = round(cx + math.cos(a) * 15)
            y = round(cy + math.sin(a) * 13)
            if 0 <= x < 32 and 0 <= y < 31 and not c.get(x, y)[3]:
                c.set(x, y, spec["ramp"][2])
                if k % 4 == 0:
                    c.set(x, y, spec["ramp"][5])

    return c.image()


def blink_frame(img, spec):
    c = Canvas(32, 31)
    src = np.asarray(img)
    for y in range(31):
        for x in range(32):
            if src[y, x, 3]:
                c.set(x, y, tuple(src[y, x, :3]))
    # Muzzle flash / core pulse.
    for x, y in ((5, 18), (26, 18), (16, 24)):
        c.set(x, y, WHITE)
        c.set(x + 1, y, spec["ramp"][5])
        c.set(x, y + 1, spec["ramp"][4])
    return c.image()

# --------------------------------------------------------------- powerups ----
def powerup(kind, frame, seed, stipple=0.18):
    c = Canvas(24, 24)
    cfg = {
        "shield": (CYAN, "shield"),
        "rapid": (ORANGE, "rapid"),
        "bomb": (RED, "bomb"),
        "life": (GREEN, "ship"),
    }[kind]
    r, glyph = cfg
    pulse = (0, 1, 2, 1)[frame]
    dy = (0, -1, 0, 1)[frame]
    cy = 12 + dy
    rnd = random.Random(seed + frame * 977 + sum(map(ord, kind)))

    # Aura: sparse 1px energy at the corners.
    for k, (ax, ay) in enumerate(((4, 5), (19, 5), (3, 18), (20, 18), (7, 2), (16, 2))):
        if (k + frame + rnd.randrange(0, 2)) % 2 == 0:
            c.set(ax, ay, r[2])
        if (k + frame) % 3 == 0:
            c.set(ax + 1, ay, r[1])

    # Capsule shell: chamfered 10x15 vessel.
    top, bot = 4, 19
    for y in range(top, bot + 1):
        inset = 2 if y in (top, bot) else (1 if y in (top + 1, bot - 1) else 0)
        for x in range(7 + inset, 17 - inset):
            if y == top or y == bot or x == 7 + inset or x == 16 - inset:
                c.set(x, y, METAL[1])
            else:
                c.set(x, y, r[1])
    # rim
    for y in range(6, 18):
        m1 = METAL[4] if hash01(8, y, seed + frame) < stipple else METAL[3]
        m2 = METAL[3] if hash01(15, y, seed + frame) < stipple else METAL[2]
        c.set(8, y, m1); c.set(15, y, m2)
    c.hline(8, 15, 6, METAL[4]); c.hline(8, 15, 17, METAL[1])
    # glass core
    c.rect(9, 7, 6, 9, r[2])
    c.rect(10, 7, 4, 7, r[3 + min(2, pulse)])
    c.rect(10, 7, 2, 2, r[5])
    c.set(11, 8, WHITE)

    # glyph in glass
    if glyph == "shield":
        pts = [(12, 9), (14, 9), (15, 10), (15, 12), (13, 15), (11, 15), (9, 12), (9, 10), (10, 9)]
        for x, y in pts:
            c.set(x, y, WHITE)
        c.hline(10, 14, 11, WHITE); c.set(12, 12, WHITE); c.set(12, 13, WHITE)
    elif glyph == "rapid":
        for ox in (0, 2):
            pts = [(11 + ox, 9), (10 + ox, 10), (11 + ox, 10), (10 + ox, 12), (12 + ox, 10), (12 + ox, 11), (11 + ox, 13)]
            for x, y in pts:
                c.set(x, y, WHITE)
    elif glyph == "bomb":
        for x, y in ((12, 11), (13, 12), (12, 13), (11, 12), (12, 12)):
            c.set(x, y, WHITE)
        c.set(12, 10, HOT); c.set(13, 9, r[5]); c.set(14, 8, WHITE)
    else:
        # mini alien ship
        c.hline(10, 13, 11, WHITE)
        c.hline(9, 14, 12, WHITE)
        c.hline(10, 13, 13, WHITE)
        c.set(12, 14, r[5]); c.set(11, 14, WHITE)

    # frame pulse highlights
    if frame == 1:
        c.set(8, 9, r[5]); c.set(15, 14, r[5])
    if frame == 2:
        c.set(7, 12, r[4]); c.set(16, 10, r[4])
    if frame == 3:
        c.set(6, 8, r[3]); c.set(17, 16, r[3])
    return c.image()

# --------------------------------------------------------------- storage ----
def quantize(img):
    arr = np.asarray(img.convert("RGBA"))
    out = np.zeros((arr.shape[0], arr.shape[1], 4), dtype=np.uint8)
    for y in range(arr.shape[0]):
        for x in range(arr.shape[1]):
            R, G, B, A = map(int, arr[y, x])
            if A == 0:
                continue
            col = snap((R, G, B))
            out[y, x] = (*col, 255)
    return Image.fromarray(out, "RGBA")


def save_sprite(img, stem):
    img = quantize(img)
    png = stem.with_suffix(".png")
    pcx = stem.with_suffix(".pcx")
    img.save(png, optimize=False)
    p = Image.new("P", img.size, 0)
    flat = []
    for c in PAL:
        flat.extend(c)
    flat = (flat + [0] * 768)[:768]
    p.putpalette(flat)
    indices = []
    cache = {}
    for R, G, B, A in img.get_flattened_data():
        if A == 0:
            indices.append(0); continue
        key = (R, G, B)
        if key not in cache:
            nd = 10**9; ni = 1
            for i in range(1, 256):
                q = PAL[i]
                d = (q[0]-R)**2 + (q[1]-G)**2 + (q[2]-B)**2
                if d < nd: nd, ni = d, i
            cache[key] = ni
        indices.append(cache[key])
    p.putdata(indices)
    p.save(pcx, format="PCX")
    return png, pcx

# --------------------------------------------------------------- sheet ------
def checker(draw, x, y, w, h, cell=8):
    for yy in range(y, y+h, cell):
        for xx in range(x, x+w, cell):
            if ((xx-x)//cell + (yy-y)//cell) % 2 == 0:
                draw.rectangle([xx, yy, min(x+w-1, xx+cell-1), min(y+h-1, yy+cell-1)], fill=(15, 17, 23))

def sheet(enemy_items, power_items, out_path, seed):
    W, H = 1800, 1280
    im = Image.new("RGB", (W, H), (8, 9, 13))
    d = ImageDraw.Draw(im)
    # header
    d.rectangle([0, 0, W, 88], fill=(130, 8, 4))
    d.rectangle([0, 86, W, 90], fill=GOLD[4])
    text(d, "ALIEN ALLEY", 28, 18, 4, GOLD[5], BLACK)
    text(d, "DETERMINISTIC SPRITE LAB", 28, 58, 2, WHITE, BLACK)
    text(d, f"SEED {seed}", W - 250, 24, 2, GOLD[3], BLACK)
    text(d, "VGA PALETTE / INDEX-0 ALPHA", W - 430, 50, 1, WHITE, BLACK)
    # original reference
    ref = quantize(Image.open(ALIEN_SRC)).resize((80, 78), Image.Resampling.NEAREST)
    d.text((W-120, 12), "ORIG", fill=WHITE)
    im.paste(ref, (W-112, 26), ref)

    # enemy grid
    text(d, "ENEMY VARIANTS", 30, 108, 2, GOLD[4], BLACK)
    cw, ch = 430, 260
    for i, (spec, img) in enumerate(enemy_items):
        col, row = i % 4, i // 4
        x, y = 30 + col*cw, 140 + row*ch
        d.rectangle([x, y, x+cw-14, y+ch-12], fill=(14, 16, 22), outline=(49, 53, 64))
        text(d, spec["name"], x+16, y+14, 2, GOLD[4], BLACK)
        text(d, spec["role"], x+16, y+38, 1, WHITE, BLACK)
        big = img.resize((img.width*6, img.height*6), Image.Resampling.NEAREST)
        im.paste(big, (x + (cw-14-big.width)//2, y+62), big)
        # ramp
        for k, c in enumerate(spec["ramp"]):
            d.rectangle([x+16+k*18, y+ch-38, x+31+k*18, y+ch-25], fill=c)
        text(d, f"{spec['slug']}.pcx", x+cw-150, y+ch-36, 1, (150,150,160), BLACK)

    # powerups
    py0 = 140 + 2*ch + 8
    text(d, "POWERUP CAPSULES / 4-FRAME PULSE", 30, py0, 2, CYAN[5], BLACK)
    for i, (name, role, frames) in enumerate(power_items):
        col, row = i % 2, i // 2
        gx = 30 + col*870
        gy = py0 + 30 + row*238
        d.rectangle([gx, gy, gx+840, gy+218], fill=(14, 16, 22), outline=(49, 53, 64))
        text(d, name, gx+14, gy+12, 2, WHITE, BLACK)
        text(d, role, gx+14, gy+36, 1, (185,185,195), BLACK)
        for f, img in enumerate(frames):
            big = img.resize((img.width*6, img.height*6), Image.Resampling.NEAREST)
            im.paste(big, (gx+18+f*151, gy+58), big)
            text(d, str(f), gx+82+f*151, gy+198, 1, GOLD[4], BLACK)

    # footer
    fy = H - 92
    d.rectangle([0, fy, W, fy+2], fill=(90, 90, 100))
    text(d, "ORIGINAL 32x31 ALIEN + PROCEDURAL PARTS", 30, fy+20, 1, WHITE, BLACK)
    text(d, "PCX: 8-BIT / 256-COLOUR / INDEX 0 TRANSPARENT", 30, fy+40, 1, GOLD[3], BLACK)
    text(d, "OUTPUTS: PNG + PCX + MANIFEST", W-440, fy+20, 1, WHITE, BLACK)
    text(d, "REPRODUCIBLE WITH --seed", W-440, fy+40, 1, GOLD[3], BLACK)
    im.save(out_path, optimize=True)
    print(f"sheet: {out_path} ({im.width}x{im.height})")

# --------------------------------------------------------------- main -------
ENEMIES = [
    dict(id=0, slug="grunt", name="GRUNT", role="LINE FIGHTER", ramp=GREEN, sx=1.00, cockpit=1),
    dict(id=1, slug="scout", name="SCOUT", role="RECON / FAST", ramp=CYAN, sx=0.80, antenna=1, cockpit=1),
    dict(id=2, slug="raider", name="RAIDER", role="ASSAULT", ramp=RED, sx=0.93, guns=1, spikes=1, cockpit=1),
    dict(id=3, slug="bomber", name="BOMBER", role="SIEGE / PODS", ramp=ORANGE, sx=1.00, pods=1, cockpit=1),
    dict(id=4, slug="lancer", name="LANCER", role="INTERCEPTOR", ramp=VIOLET, sx=0.93, antenna=1, spikes=1, cockpit=1),
    dict(id=5, slug="guardian", name="GUARDIAN", role="SHIELDED", ramp=BLUE, sx=0.97, shield=1, cockpit=1),
    dict(id=6, slug="wasp", name="WASP", role="SWARM", ramp=YELLOW, sx=0.76, spikes=1, guns=1, cockpit=1),
    dict(id=7, slug="elite", name="ELITE", role="COMMAND", ramp=GOLD, sx=1.00, armor=1, spikes=1, pods=1, cockpit=1),
]
POWERUPS = [
    ("SHIELD CELL", "RECHARGE 1 SHIELD", "shield"),
    ("RAPID FIRE", "TEMPORARY TWIN RATE", "rapid"),
    ("SUPER BOMB", "CLEAR THE SCREEN", "bomb"),
    ("EXTRA LIFE", "ONE MORE SHIP", "life"),
]

def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--seed", type=int, default=1994)
    ap.add_argument("--stipple", type=float, default=0.36)
    ap.add_argument("--out", type=Path, default=DEFAULT_OUT)
    ap.add_argument("--sheet", type=Path, default=DEFAULT_SHEET)
    args = ap.parse_args()
    args.out = args.out if args.out.is_absolute() else (ROOT / args.out)
    args.sheet = args.sheet if args.sheet.is_absolute() else (ROOT / args.sheet)

    out = args.out
    (out / "enemies").mkdir(parents=True, exist_ok=True)
    (out / "powerups").mkdir(parents=True, exist_ok=True)

    manifest = {"generator": "tools/sprite_lab.py", "version": 1, "seed": args.seed,
                "source": "assets/gfx/qb64/alien0.png", "transparent_index": 0,
                "palette": "assets/palette.json", "stipple": args.stipple, "enemies": [], "powerups": []}
    enemy_items = []
    for spec in ENEMIES:
        f0 = enemy(spec, args.seed, args.stipple)
        f1 = blink_frame(f0, spec)
        stem0 = out / "enemies" / f"{spec['slug']}-0"
        stem1 = out / "enemies" / f"{spec['slug']}-1"
        png0, pcx0 = save_sprite(f0, stem0)
        png1, pcx1 = save_sprite(f1, stem1)
        enemy_items.append((spec, quantize(f0)))
        manifest["enemies"].append({
            "slug": spec["slug"], "name": spec["name"], "role": spec["role"],
            "size": [32, 31], "frames": [str(png0.relative_to(ROOT)), str(png1.relative_to(ROOT))],
            "pcx": [str(pcx0.relative_to(ROOT)), str(pcx1.relative_to(ROOT))],
            "ramp": [f"#{c[0]:02x}{c[1]:02x}{c[2]:02x}" for c in spec["ramp"]],
        })

    power_items = []
    for name, role, kind in POWERUPS:
        frames = []
        for f in range(4):
            img = powerup(kind, f, args.seed, args.stipple)
            stem = out / "powerups" / f"{kind}-{f}"
            png, pcx = save_sprite(img, stem)
            frames.append(quantize(img))
        power_items.append((name, role, frames))
        manifest["powerups"].append({
            "slug": kind, "name": name, "role": role, "size": [24, 24],
            "frames": [f"assets/generated/powerups/{kind}-{i}.png" for i in range(4)],
            "pcx": [f"assets/generated/powerups/{kind}-{i}.pcx" for i in range(4)],
        })

    (out / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    args.sheet.parent.mkdir(parents=True, exist_ok=True)
    sheet(enemy_items, power_items, args.sheet, args.seed)
    print(f"wrote {len(ENEMIES)} enemy pairs and {len(POWERUPS)} powerups under {out}")

if __name__ == "__main__":
    main()
