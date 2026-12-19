# Enemy classes and powerups (Rust desktop)

Merged to `main`. This gameplay layer is in the **Rust desktop, web app and
Android APK**; the C port still runs the 1994 baseline rules.

## Enemy classes

| Class | Art | Points | HP | Fall | Drift | Fire lock | Drop chance |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Grunt | `grunt` | 10 | 1 | 100 | 100 | 1.7 s | 10% |
| Scout | `scout` | 15 | 1 | 132 | 155 | 2.2 s | 16% |
| Raider | `raider` | 20 | 1 | 114 | 122 | 1.3 s | 22% |
| Bomber | `bomber` | 30 | 2 | 76 | 62 | 1.9 s | 35% |

Spawn weights are approximately Grunt 45%, Scout 25%, Raider 20%, Bomber 10%.
A Bomber takes two hits; the others take one. Each class has normal and blink
frames from `assets/generated/enemies/`.

## Powerups

Powerups fall at 45 px/s and are collected by touching them with the hero.

| Powerup | Effect |
| --- | --- |
| Shield Cell | Restores one shield segment, capped at five; a cyan shield capsule and timer bar show for 4 s after pickup. |
| Rapid Fire | For 8 seconds, holding fire auto-fires every 0.085 s; a top-right HUD capsule and timer bar show the remaining time. |
| Super Bomb | Destroys every alien, awards its points, and clears alien bolts; a red bomb capsule and charge bar show for 3 s after pickup. |

The top-right playfield column stacks the three active-pickup indicators in
fixed rows: rapid fire at y=4, shield at y=30, super-bomb at y=56. Each is the
20x20 powerup capsule with a 2 px drain bar underneath; the shield timer runs
for `SHIELD_TIME` 4 s and the bomb charge for `BOMB_TIME` 3 s. Rust and HTML use
the same placement, durations and decay.

Drop roll: 45% shield, 35% rapid, 20% bomb, only after a qualifying class drop.
Bomb kills do not chain into more drops.

## Run the demo

```text
cd rust
cargo build
.\target\debug\alien-alley.exe --state play --demo --grid --window 1280x800
```

`--demo` places all four enemy classes and all three powerups in a fixed layout;
normal play uses the same spawn and drop systems without the fixed layout.

## Video

- `docs/videos/enemy-powerups.mp4` (7 s, silent)
- `docs/videos/enemy-powerups.gif` (inline version)
- `docs/images/enemy-powerups-timeline.png` (0-6 s contact sheet)

The scripted demo freezes enemies and pickup positions, then walks the hero
through three pickups so the actual collision/apply/HUD path can be inspected:

1. **0.0-0.8 s** - shield pickup; the shield bar grows and the SHIELD +1 toast,
   burst ring and chime fire.
2. **~0.9 s** - rapid-fire pickup; the RAPID FIRE toast and top-right
   capsule/timer appear.
3. **2.0-3.0 s** - sustained rapid fire and kills.
4. **~3.0 s** - a second wave is placed for the bomb test.
5. **~3.8 s** - super-bomb pickup; SUPER BOMB toast, screen clear; score 105.
6. **4.0-7.0 s** - clean playfield, rapid HUD still counting down.

The demo Bomber starts damaged so the new damage state is visible: two health
pips above it, the missing pip dark, plus the persistent ember scar. A
non-lethal hit adds a 0.12 s red flash.

### What the recordings exposed

The first capture returned to the title by ~2 s: demo aliens were still falling,
so the Grunt rammed the autopilot. Freezing demo enemies fixed the test harness.

The second capture picked up rapid fire before shield because the hero started
at centre and crossed x=105 on the way to x=55; the later shield toast overwrote
RAPID FIRE. Starting the autopilot at the shield and sequencing the path fixed
the feedback demonstration.

### Is it complete?

Not yet feature-complete. Feedback and the damage state are real and the layer
is shipped on Windows, web and Android. Shield, rapid and bomb all show toast +
burst + chime, and each has a lingering top-right HUD capsule with a drain bar
(shield 4 s, rapid 8 s, bomb charge 3 s). These gaps remain:

- Bomber shows hit flash, two-pip health and a persistent scar.
- Enemy classes still differ in stats, not AI/attack patterns.
- Balance, drop rates and long-run randomness are first-pass.
- The demo's second-wave replacement discards surviving first-wave enemies;
  that is test-only behaviour.
- C parity is not included.

## Wave, combo and boss overlays

- Alien waves release **8 aliens**; the next wave starts after the field clears.
- Every **fifth wave** is a boss wave: a 2× Elite command ship with a 20+ HP bar.
- The boss bar is a 200×5 px top strip; the combo badge sits top-left; the
  pickup toast moves below the boss bar; the WAVE/BOSS WAVE banner sits below
  the boss sprite.
- Combo increments on each kill, resets on shield damage/ram, expires after
  3.5 s; the multiplier caps at ×5 and multiplies the kill score.

Overlay layout captured at both requested resolutions:

- `docs/images/overlays-1280x800.png`
- `docs/images/overlays-960x600.png`
- `docs/images/html-overlays-1280x800.png`
- `docs/images/html-overlays-960x600.png`

The overlays remain inside the 320×200 target, so they go through the same
screen-door shader as the game. No HUD shrink or native-resolution change was
needed.

## Assets

- `assets/generated/enemies/{grunt,scout,raider,bomber}-{0,1}.png`
- `assets/generated/powerups/{shield,rapid,bomb}-{0..3}.png`
- `assets/audio/sfx/pickup.wav` - generated two-tone pickup chime.
- The matching PCX files and `assets/generated/manifest.json` are generated by
  `tools/sprite_lab.py` and committed with the art.

## Still open

- Balance values are first-pass (points, drop rates, Bomber HP).
- Enemy classes do not have unique attack patterns yet; only speed, fire
  frequency/chance and HP differ.
- The C baseline does not include this layer.
