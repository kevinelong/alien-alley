#!/usr/bin/env python3
"""
Alien Alley asset converter: 1994 PCX art -> modern RGBA PNG for a Rust build.

Rules taken from the original Turbo C source (GAMESRC/BITBLT.C and ALIEN3.C):
  * Sprites are blitted with palette index 0 as the transparent color key
    (BltPlanar / BltVideoMem test `if (*Bitmap != 0)`).
  * Screen art and HUD digits are blitted with Blt*NoTransparent, so index 0
    is real black and must stay opaque.
  * Sprite position is the bitmap centre: OriginX = W/2, OriginY = H/2.
  * Sprite sheets (SPRITES/*.PCX) carry a .CSD descriptor: one line per sprite,
    "name x1 y1 x2 y2" with INCLUSIVE pixel coordinates.

Output is deterministic: same inputs -> byte-identical PNGs and manifest.
Run from the repo root:  python tools/convert_assets.py
"""

from __future__ import annotations

import hashlib
import json
import re
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
BOOK_GFX = ROOT / "upstream/original-1994/source/gamesrc/GAMESRC"
BOOK_SHEETS = BOOK_GFX / "SPRITES"
QB64_GFX = ROOT / "upstream/a740g-Alien-Alley/dat/gfx"
OUT = ROOT / "assets"

# Files whose index-0 pixels are transparent (sprite blits).
BOOK_SPRITES = {
    "HERO.PCX", "ALIEN.PCX", "MISSILE.PCX", "MTRAILU.PCX", "MTRAILD.PCX",
    "EXP1.PCX", "EXP2.PCX", "EXP3.PCX", "EXP4.PCX", "EXP5.PCX",
    "SHIP1.PCX", "SHIP2.PCX", "SHIP3.PCX", "SHIP4.PCX", "BALL.PCX",
}
# Everything else in the book set is opaque (title screen, tiles, digits, HUD).
QB64_SPRITES = {
    "hero0.pcx", "hero1.pcx", "alien0.pcx", "alien1.pcx",
    "explosion0.pcx", "explosion1.pcx", "explosion2.pcx",
    "explosion3.pcx", "explosion4.pcx",
    "missile.pcx", "missiletrailup.pcx", "missiletraildn.pcx",
}


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def load_pcx(path: Path) -> Image.Image:
    im = Image.open(path)
    if im.mode != "P":
        im = im.convert("P")
    return im


def to_rgba(im: Image.Image, key_zero: bool) -> Image.Image:
    """Paletted PCX -> straight-alpha RGBA. Index 0 -> alpha 0 when keyed."""
    pal = im.getpalette()
    if pal is None:
        raise SystemExit(f"no palette in {im!r}")
    pal = (pal + [0] * 768)[:768]
    rgba = im.convert("RGBA")
    if not key_zero:
        return rgba
    # Work from the palette indices: index 0 is the transparent key.
    idx = im.load()
    out = Image.new("RGBA", rgba.size)
    op = out.load()
    for y in range(rgba.height):
        for x in range(rgba.width):
            i = idx[x, y]
            if i == 0:
                op[x, y] = (0, 0, 0, 0)
            else:
                op[x, y] = (pal[i * 3], pal[i * 3 + 1], pal[i * 3 + 2], 255)
    return out


def convert_set(src_dir: Path, names: set[str] | None, keyed: set[str],
                out_dir: Path, tag: str, entries: list[dict]) -> None:
    out_dir.mkdir(parents=True, exist_ok=True)
    files = sorted(p for p in src_dir.iterdir() if p.suffix.lower() == ".pcx")
    if names is not None:
        files = [p for p in files if p.name in names]
    for p in files:
        key = p.name in keyed
        im = load_pcx(p)
        rgba = to_rgba(im, key)
        dst = out_dir / (p.stem.lower() + ".png")
        rgba.save(dst, "PNG", optimize=False, compress_level=9)
        entries.append({
            "name": p.stem.lower(),
            "set": tag,
            "file": dst.relative_to(ROOT).as_posix(),
            "w": rgba.width,
            "h": rgba.height,
            "origin": [rgba.width // 2, rgba.height // 2],
            "alpha": "color-key-0" if key else "opaque",
            "source": p.relative_to(ROOT).as_posix(),
            "source_sha256": sha256(p),
            "output_sha256": sha256(dst),
        })


def parse_csd(path: Path) -> list[tuple[str, int, int, int, int]]:
    rows = []
    for line in path.read_text().splitlines():
        line = line.strip()
        if not line:
            continue
        m = re.match(r"(\S+)\s+(-?\d+)\s+(-?\d+)\s+(-?\d+)\s+(-?\d+)", line)
        if not m:
            continue
        rows.append(
            (m.group(1), int(m.group(2)), int(m.group(3)),
             int(m.group(4)), int(m.group(5)))
        )
    return rows


def slice_sheet(sheet: Path, csd: Path, out_dir: Path, tag: str,
                entries: list[dict]) -> None:
    out_dir.mkdir(parents=True, exist_ok=True)
    im = load_pcx(sheet)
    idx = im.load()
    pal = (im.getpalette() + [0] * 768)[:768]
    for name, x1, y1, x2, y2 in parse_csd(csd):
        box = (x1, y1, x2 + 1, y2 + 1)  # inclusive -> half-open
        w, h = box[2] - box[0], box[3] - box[1]
        out = Image.new("RGBA", (w, h))
        op = out.load()
        for y in range(h):
            for x in range(w):
                i = idx[box[0] + x, box[1] + y]
                if i == 0:
                    op[x, y] = (0, 0, 0, 0)
                else:
                    op[x, y] = (pal[i * 3], pal[i * 3 + 1], pal[i * 3 + 2], 255)
        dst = out_dir / f"{name.lower()}.png"
        out.save(dst, "PNG", optimize=False, compress_level=9)
        entries.append({
            "name": f"{tag}_{name.lower()}",
            "set": tag,
            "file": dst.relative_to(ROOT).as_posix(),
            "w": w,
            "h": h,
            "origin": [w // 2, h // 2],
            "alpha": "color-key-0",
            "rect": [x1, y1, x2, y2],
            "source": sheet.relative_to(ROOT).as_posix(),
            "source_sha256": sha256(sheet),
            "output_sha256": sha256(dst),
        })


def contact_sheet(entries: list[dict], out_path: Path, scale: int = 4) -> None:
    """Grid of the canonical (qb64) sprite set, nearest-neighbour, dark bg."""
    items = [e for e in entries if e["set"] == "qb64"]
    items.sort(key=lambda e: e["file"])
    cell_w = max(e["w"] for e in items) * scale + 16
    cell_h = max(e["h"] for e in items) * scale + 16
    cols = 8
    rows = (len(items) + cols - 1) // cols
    sheet = Image.new("RGBA", (cols * cell_w, rows * cell_h), (18, 20, 28, 255))
    for i, e in enumerate(items):
        img = Image.open(ROOT / e["file"]).convert("RGBA")
        img = img.resize((img.width * scale, img.height * scale), Image.NEAREST)
        x = (i % cols) * cell_w + (cell_w - img.width) // 2
        y = (i // cols) * cell_h + (cell_h - img.height) // 2
        sheet.alpha_composite(img, (x, y))
    out_path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(out_path, "PNG", optimize=False, compress_level=9)


def write_palette(entries: list[dict]) -> None:
    p = BOOK_GFX / "PALETTE.PCX"
    im = load_pcx(p)
    pal = (im.getpalette() + [0] * 768)[:768]
    colors = [[pal[i * 3], pal[i * 3 + 1], pal[i * 3 + 2]] for i in range(256)]
    dst = OUT / "palette.json"
    dst.write_text(json.dumps({
        "source": p.relative_to(ROOT).as_posix(),
        "source_sha256": sha256(p),
        "note": "VGA 6-bit DAC palette values, 0-63, read via the 5x5 "
                "PALETTE.PCX carrier exactly as ALIEN3.C does.",
        "rgb6": colors,
    }, indent=1) + "\n")


def main() -> int:
    gfx = OUT / "gfx"
    entries: list[dict] = []

    convert_set(BOOK_GFX, {p.name for p in BOOK_GFX.glob("*.PCX")},
                BOOK_SPRITES, gfx / "book", "book", entries)
    convert_set(QB64_GFX, None, QB64_SPRITES, gfx / "qb64", "qb64", entries)

    slice_sheet(BOOK_SHEETS / "ALIENSPR.PCX", BOOK_SHEETS / "ALIENSPR.CSD",
                gfx / "sheets/alienspr", "alienspr", entries)
    slice_sheet(BOOK_SHEETS / "TILES.PCX", BOOK_SHEETS / "TILES.CSD",
                gfx / "sheets/tiles", "tiles", entries)

    write_palette(entries)
    contact_sheet(entries, OUT / "contact-sheet.png")

    import shutil

    (OUT / "audio/sfx").mkdir(parents=True, exist_ok=True)
    (OUT / "audio/midi").mkdir(parents=True, exist_ok=True)
    for p in sorted((QB64_GFX.parent / "sfx/snd").glob("*.wav")):
        shutil.copy2(p, OUT / "audio/sfx" / p.name)
    for p in sorted((QB64_GFX.parent / "sfx/mus").glob("*.mid")):
        shutil.copy2(p, OUT / "audio/midi" / p.name.lower())

    audio = []
    for p in sorted((QB64_GFX.parent / "sfx/snd").glob("*.wav")):
        audio.append({
            "name": p.stem,
            "kind": "sfx",
            "file": f"assets/audio/sfx/{p.name}",
            "source": p.relative_to(ROOT).as_posix(),
            "source_sha256": sha256(p),
        })
    for p in sorted((QB64_GFX.parent / "sfx/mus").glob("*.mid")):
        audio.append({
            "name": p.stem,
            "kind": "midi",
            "file": f"assets/audio/midi/{p.name.lower()}",
            "source": p.relative_to(ROOT).as_posix(),
            "source_sha256": sha256(p),
        })
    for p in sorted((OUT / "audio/music").glob("*.ogg")):
        audio.append({
            "name": p.stem,
            "kind": "music",
            "file": p.relative_to(ROOT).as_posix(),
            "output_sha256": sha256(p),
            "rendered_by": "tools/render_music.sh: fluidsynth -g 0.5 -r 44100 "
                           "(FluidR3_GM.sf2, Debian fluid-soundfont-gm), "
                           "ffmpeg loudnorm I=-18 TP=-2, libvorbis q5",
        })

    manifest = {
        "generated_by": "tools/convert_assets.py",
        "conversion": {
            "sprite_alpha": "palette index 0 -> alpha 0 (BITBLT.C: `*Bitmap != 0`)",
            "opaque": "Blt*NoTransparent art keeps index 0 as black",
            "sprite_origin": "bitmap centre (ALIEN3.C LoadSprites)",
            "native_resolution": [320, 200],
            "playfield_height": 170,
            "status_height": 30,
            "tile_size": [32, 32],
        },
        "sources": {
            "book1994": "upstream/original-1994/source/gamesrc/GAMESRC",
            "qb64": "upstream/a740g-Alien-Alley/dat/gfx",
        },
        "gfx": entries,
        "audio": audio,
    }
    (OUT / "manifest.json").write_text(json.dumps(manifest, indent=1) + "\n")
    print(f"wrote {len(entries)} PNGs, {len(audio)} audio entries, "
          f"{OUT.relative_to(ROOT)}/manifest.json")
    return 0


if __name__ == "__main__":
    sys.exit(main())
