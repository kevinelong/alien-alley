#!/usr/bin/env python3
"""
Build alien-alley.html: one self-contained page with every asset embedded.

web/template.html holds the readable code and prose. This script injects:
  * ASSETS: images/music/sfx as base64 data URIs
  * the asset table in the documentation section
  * build statistics in the footer
  * the version string

Run from the repo root:  python tools/build_html.py
"""

from __future__ import annotations

import base64
import json
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
TEMPLATE = ROOT / "web/template.html"
OUT = ROOT / "alien-alley.html"
VERSION = "0.11.2"

GFX = ROOT / "assets/gfx/qb64"
AUDIO = ROOT / "assets/audio"
GENERATED = ROOT / "assets/generated"

IMAGES = {
    "title": ("title.png", "Title page. Opaque, 320x200."),
    "panelRed": ("panel-red.png", "50x20 blank red patch from the title PCX (no text or shadow)."),
    "hud0": ("hud0.png", "Status panel, gun-blink frame 0. Opaque."),
    "hud1": ("hud1.png", "Status panel, gun-blink frame 1."),
    "hero0": ("hero0.png", "Player ship, frame 0. Index 0 -> alpha."),
    "hero1": ("hero1.png", "Player ship, frame 1 (blink)."),
    "alien0": ("alien0.png", "Alien ship, frame 0."),
    "alien1": ("alien1.png", "Alien ship, frame 1 (blink)."),
    "explosion0": ("explosion0.png", "Explosion frame 0 of 5."),
    "explosion1": ("explosion1.png", "Explosion frame 1 of 5."),
    "explosion2": ("explosion2.png", "Explosion frame 2 of 5."),
    "explosion3": ("explosion3.png", "Explosion frame 3 of 5."),
    "explosion4": ("explosion4.png", "Explosion frame 4 of 5."),
    "missile": ("missile.png", "3x3 bolt, shared by both sides."),
    "trailUp": ("missiletrailup.png", "3x7 trail drawn above a hero bolt."),
    "trailDn": ("missiletraildn.png", "3x7 trail drawn below an alien bolt."),
    "stars1": ("stars1.png", "Starfield tile (70% of the map). Opaque."),
    "stars2": ("stars2.png", "Denser starfield tile (28%). Opaque."),
    "earth": ("earth.png", "Planet tile (2%). Opaque."),
}
for i in range(10):
    IMAGES[f"d{i}"] = (f"{i}.png", f"HUD digit {i}. Opaque, 8x7.")

MUSIC = {
    "intro": ("alienintro.ogg", "Title music. Rendered from alienintro.mid."),
    "main": ("alienmain.ogg", "Gameplay loop (143 s). Rendered from alienmain.mid."),
    "end": ("alienend.ogg", "Game-over fanfare. Rendered from alienend.mid."),
}
SOUNDS = {
    "laser": ("laser.wav", "Shot sound, 11 kHz 16-bit mono."),
    "explode": ("explode.wav", "Explosion sound, 11 kHz 16-bit mono."),
    "pickup": ("pickup.wav", "Two-tone powerup chime, 22 kHz 16-bit mono."),
}

EXTRA_IMAGES = []
for k in ("grunt", "scout", "raider", "bomber"):
    for f in (0, 1):
        EXTRA_IMAGES.append((f"enemy_{k}_{f}", GENERATED / "enemies" / f"{k}-{f}.png",
                             f"{k.title()} frame {f}."))
for f in (0, 1):
    EXTRA_IMAGES.append((f"boss_{f}", GENERATED / "enemies" / f"elite-{f}.png",
                         f"Command-ship boss frame {f}."))
for k in ("shield", "rapid", "bomb"):
    for f in range(4):
        EXTRA_IMAGES.append((f"pu_{k}_{f}", GENERATED / "powerups" / f"{k}-{f}.png",
                             f"{k.title()} capsule frame {f}."))


def data_uri(path: Path, mime: str) -> str:
    b64 = base64.b64encode(path.read_bytes()).decode("ascii")
    return f"data:{mime};base64,{b64}"


def human(n: int) -> str:
    return f"{n / 1024:.1f} KB"


def main() -> int:
    assets = {"images": {}, "music": {}, "sounds": {}}
    rows = []
    total = 0

    for key, (name, role) in IMAGES.items():
        p = GFX / name
        assets["images"][key] = data_uri(p, "image/png")
        w, h = Image.open(p).size
        total += p.stat().st_size
        rows.append((name, f"{w}x{h}", p.stat().st_size, role))

    for key, p, role in EXTRA_IMAGES:
        assets["images"][key] = data_uri(p, "image/png")
        w, h = Image.open(p).size
        total += p.stat().st_size
        rows.append((p.name, f"{w}x{h}", p.stat().st_size, role))

    for key, (name, role) in MUSIC.items():
        p = AUDIO / "music" / name
        assets["music"][key] = data_uri(p, "audio/ogg")
        total += p.stat().st_size
        rows.append((name, "audio", p.stat().st_size, role))

    for key, (name, role) in SOUNDS.items():
        p = AUDIO / "sfx" / name
        assets["sounds"][key] = data_uri(p, "audio/wav")
        total += p.stat().st_size
        rows.append((name, "audio", p.stat().st_size, role))

    table = "\n".join(
        f"      <tr><td><code>{name}</code></td><td>{dims}</td>"
        f"<td>{human(size)}</td><td>{role}</td></tr>"
        for name, dims, size, role in rows
    )

    html = TEMPLATE.read_text(encoding="utf-8")
    payload = json.dumps(assets, indent=1)
    html = html.replace("/*__ASSETS_JSON__*/", payload)
    font_b64 = base64.b64encode((ROOT / "assets/font/ocra8.bin").read_bytes()).decode("ascii")
    html = html.replace("__FONT8X8_B64__", font_b64)
    html = html.replace("<!--__ASSET_TABLE__-->",
                        "    <table>\n"
                        "      <thead><tr><th>File</th><th>Size</th>"
                        "<th>Bytes</th><th>Role</th></tr></thead>\n"
                        "      <tbody>\n" + table + "\n      </tbody>\n"
                        "    </table>")
    html = html.replace("${VERSION}", VERSION)
    compare = base64.b64encode((ROOT / "docs/images/gameplay-compare.png").read_bytes()).decode("ascii")
    html = html.replace("__COMPARE_IMG__", compare)

    tmp = OUT.with_suffix(".html.tmp")
    tmp.write_text(html, encoding="utf-8", newline="\n")
    tmp.replace(OUT)

    size = OUT.stat().st_size
    stats = (f"{len(rows)} assets, {total / (1024 * 1024):.2f} MB of binary, "
             f"{size / (1024 * 1024):.2f} MB as one HTML file "
             f"(base64 adds {(size / total - 1) * 100:.0f}% plus the prose and code).")
    # The stats string itself belongs in the page; rebuild once with it, since
    # its length affects the final size only in the third decimal place.
    html = html.replace("<!--__BUILD_STATS__-->", stats)
    tmp.write_text(html, encoding="utf-8", newline="\n")
    tmp.replace(OUT)

    # GitHub Pages entry point: the same self-contained file at the root.
    index = ROOT / "index.html"
    index.write_bytes(OUT.read_bytes())
    print(f"wrote {OUT.relative_to(ROOT)} and {index.relative_to(ROOT)} ({size / (1024 * 1024):.2f} MB)")
    print(stats)
    return 0


if __name__ == "__main__":
    sys.exit(main())
