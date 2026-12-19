#!/usr/bin/env python3
"""Fail until the HUD shows shield and bomb powerups in both targets."""
import pathlib
import re
import sys

root = pathlib.Path(__file__).resolve().parents[1]
problems = []

game = (root / "rust/src/game.rs").read_text(encoding="utf-8", errors="replace")
m = re.search(r"fn draw_hud\(&self, gfx: &Gfx\) \{(.*?)\n    \}\n\}", game, re.S)
hud = m.group(1) if m else ""
if "PowerUpKind::Shield" not in hud:
    problems.append("rust draw_hud does not draw a shield powerup indicator")
if "PowerUpKind::Bomb" not in hud:
    problems.append("rust draw_hud does not draw a super-bomb powerup indicator")

html = (root / "alien-alley.html").read_text(encoding="utf-8", errors="replace")
m = re.search(r"function drawHud\(\) \{(.*?)\n\}", html, re.S)
hhud = m.group(1) if m else ""
if "IMG.powerup[0]" not in hhud and "shield" not in hhud.lower():
    problems.append("HTML drawHud does not draw a shield powerup indicator")
if "IMG.powerup[2]" not in hhud and "bomb" not in hhud.lower():
    problems.append("HTML drawHud does not draw a super-bomb powerup indicator")

notes = (root / "docs/ENEMY-POWERUPS.md").read_text(encoding="utf-8", errors="replace")
if "Powerup visuals are not yet in the HUD" in notes:
    problems.append("docs/ENEMY-POWERUPS.md still lists the missing HUD visuals as open")

if problems:
    for p in problems:
        print("FAIL:", p)
    sys.exit(1)
print("gate-powerup-hud: PASS")
