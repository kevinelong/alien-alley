# Background planet motion (Rust desktop, web app and Android)

## The old hop

The Earth was a random cell in the 10×8 scrolling star map. Every planet was
therefore tied to a 32×32 tile row and the map's 256 px wrap. The math could be
continuous frame-to-frame, but the planet's identity changed tile rows at map
boundaries, producing the visible hop/snap at certain scroll positions.

## The entity model

Both the Rust build and the single-file web app now keep planets outside the star map:

- `Planet { x, y, vy, scale }` in `Game`.
- Planets move with `y += vy * dt`; no visible-coordinate modulo.
- A planet respawns only when its entire sprite is below the playfield:
  `y > PLAY_H + 32 * scale`; it re-enters from above with a new x.
- The star map now contains only `stars1`/`stars2`; Earth is no longer a map
  cell.
- Two planets are seeded with different scale/speed for depth.

The star map still wraps as before; only the unique planet sprites are
independent.

## Demo and evidence

```text
cd rust
.\target\release\alien-alley.exe --demo-planet --grid --window 1280x800
```

- `docs/videos/planet-pass.mp4` - 8 s silent pass
- `docs/videos/planet-pass.gif` - inline version
- `docs/images/planet-pass-timeline.png` - 1 s interval contact sheet

`cargo test` includes `planets_respawn_only_offscreen`, which asserts the star
map contains no Earth cells and that a planet crossing the bottom resets above
the screen with a valid x. The HTML port uses the same entity/update rules.
