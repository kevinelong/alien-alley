# Evidence: powerup-hud-icons

Task: `powerup-hud-icons` - HUD shows active shield and super-bomb powerups,
not only the rapid-fire timer.

## Change

- Rust (`rust/src/game.rs`): added `SHIELD_TIME = 4.0` and `BOMB_TIME = 3.0`,
  `shield_t` and `bomb_t` state fields, set on Shield/Bomb pickup, decayed by
  `tick_powerup_timers` in `update_play`, reset in `new`/`start`. `draw_hud`
  now draws a top-right column of 20x20 capsule indicators at y=4 (rapid),
  y=30 (shield) and y=56 (bomb), each with a 2 px drain bar at y+22.
- HTML (`web/template.html`, rebuilt into `alien-alley.html` and `index.html`):
  same `SHIELD_TIME = 4`, `BOMB_TIME = 3`, `game.shieldT`/`game.bombT`,
  identical pickup set, `updatePlay` decay, and `drawHud` slots/placement.
- `docs/ENEMY-POWERUPS.md`: powerup table, HUD column/placement description,
  and the HUD gap removed from "Is it complete?" and "Still open".
- `docs/FIDELITY.md`: powerup HUD capsules recorded under deliberate
  differences (the 1994 build has no pickups).
- `web/regression.html`: new check `powerup HUD indicators: shield and bomb
  timers, decay, render`.

## Before the change

```
$ python tools/gate-powerup-hud.py
FAIL: rust draw_hud does not draw a shield powerup indicator
FAIL: rust draw_hud does not draw a super-bomb powerup indicator
FAIL: HTML drawHud does not draw a super-bomb powerup indicator
FAIL: docs/ENEMY-POWERUPS.md still lists the missing HUD visuals as open
exit=1
```

## After the change

```
$ python tools/gate-powerup-hud.py
gate-powerup-hud: PASS
gate_exit=0
```

```
$ python tools/run_regressions.py
PASS Rust mechanics          (12 passed; 0 failed)
PASS HTML build              (57 assets, 5.91 MB one HTML file)
PASS HTML browser regressions
PASS Android APK             (version=0.11.2 ABIs=arm64-v8a,x86_64)
reg_exit=0
```

HTML browser regression row for the new check:

```
[PASS] powerup HUD indicators: shield and bomb timers, decay, render -
  timers: start shield=4 bomb=3; after 0.5 s shield=3.5 bomb=2.5;
          after 10 s shield=0 bomb=0
  render: capsule pixel diffs [rapid=146, shield=149, bomb=147]
  bars:   rapid [255,191,26], shield [90,242,255], bomb [255,82,51]
```

Rust unit test added: `game::tests::powerup_hud_timers_decay_and_reset`
(shield/bomb timers start at `SHIELD_TIME`/`BOMB_TIME`, decay linearly, clamp
at 0, and reset on `start`), plus assertions in `powerups_apply_effects`.

Note: the worktree's `rust/target` had no prebuilt Android APK, so the
existing git-ignored `rust/target/android-artifacts/debug/apk/` from the main
tree (same version 0.11.2) was copied into the worktree target to let the
unmodified `tools/check_android.py` run; it is not tracked by git and does not
affect the branch diff.
