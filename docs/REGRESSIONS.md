# Regression coverage

Run everything:

```text
python tools/run_regressions.py
```

The runner executes:

1. `cargo test --manifest-path rust/Cargo.toml`
2. `python tools/build_html.py`
3. `python tools/html_regression.py`
4. `python tools/check_android.py`

## Rust mechanics — 11 tests

- `rapid_fire_accepts_tap_or_hold` — regression for taps during auto-fire cooldown,
  held auto-fire, empty trigger and cooldown blocking.
- `every_formation_spawns_in_bounds` — VEE/PINCER/ESCORT/SWARM spawn count,
  bounds, y-entry, HP, Pincer class order and Escort's leading Bomber.
- `boss_phase_and_volley_regressions` — no phase flip above 50% HP; phase flip
  at 50%; flash/spark/hit-stop; phase-1 three bolts; phase-2 five bolts with
  both lateral directions.
- `wave_advance_schedules_boss_every_five` — wave increments, boss insertion,
  spawn quota and banner.
- `waves_spawn_boss_and_combo_multiplies` — combo multiplier and boss wave.
- `powerups_apply_effects` — shield, rapid and bomb.
- `powerup_caps_and_juice_cleanup` — shield cap at 5, bomb clear/flash/hit-stop,
  particle expiry.
- `planets_respawn_only_offscreen` — no Earth map cells and off-screen reset.
- `map_contains_only_stars` — map cell values are stars only.
- `high_score_file_round_trip` — ten-line score file.
- `window_preset_cycle` — F2 preset sequence.

## HTML browser — 11 tests

`web/regression.html` loads the production `alien-alley.html` in an iframe over
a temporary local HTTP server. `tools/html_regression.py` drives headless Chrome
with a virtual-time budget, steps `update()` deterministically, and parses the
DOM result.

Covers: load/version, held and tapped rapid fire, pointer-held rapid fire, all
formations, boss phase transition, phase-2 fan velocity, powerups, planets/map,
combo and boss scheduling, high-score `localStorage`, and the overlay render
path.

## Android package

`tools/check_android.py` checks:

- Cargo version equals APK `versionName`
- package `com.kevinelong.alienalley`
- arm64-v8a + x86_64
- Java-visible `libalienalley.so` in both ABIs
- debug signature verification

It validates the package, not emulator gameplay; emulator screenshots are kept
in `docs/images/android-0.11.2-*.png`.

## Visual evidence

The audit matrix is `docs/images/visual-audit-matrix.png`; written findings are
in `docs/VISUAL-AUDIT-2026-12-12.md`.
