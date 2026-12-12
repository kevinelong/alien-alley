# Wave formations, two-phase boss and juice

Shipped in v0.11.0 on Rust desktop, HTML and Android.

![Formations and boss phases](images/formations-boss-juice.png)

HTML captures: `docs/images/html-pincer-1280.png`, `docs/images/html-boss2-1280.png`.

## Wave formations

Each wave cycles a formation and releases eight aliens in groups of two:

- **VEE** - symmetric wing pairs; Scouts and Grunts.
- **PINCER** - Raiders from the left, Scouts from the right, staggered down the screen.
- **ESCORT** - a center Bomber with Scouts, Raiders and Grunts around it.
- **SWARM** - fast, randomly placed Scouts with occasional Raiders.

The wave banner names the wave and formation, for example `WAVE 2 PINCER`.

## Two-phase boss

- Phase 1: three straight bolts every 1.35 s.
- At 50% HP: `ENRAGED`, faster movement, five-fan spread every 0.82 s,
  orange boss bar, red tint, sparks and a screen flash.
- Bolts now carry a horizontal velocity, so the phase-2 fan actually spreads.

## Juice

- Hit-stop on enemy hits, kills, boss hits, phase change and player damage.
- Spark particles on every non-lethal hit and kill; larger bursts on boss death/phase change.
- Full-screen red/white flash on phase change, bombs and player damage.
- Boss phase banner and orange phase-2 health bar.

## Demo scenes

```text
cargo run --release -- --demo-scene formation-vee --grid --window 1284x804
cargo run --release -- --demo-scene formation-pincer --grid --window 1284x804
cargo run --release -- --demo-scene formation-escort --grid --window 1284x804
cargo run --release -- --demo-scene formation-swarm --grid --window 1284x804
cargo run --release -- --demo-scene boss1 --grid --window 1284x804
cargo run --release -- --demo-scene boss2 --grid --window 1284x804
```

Verified: `cargo test` 5/5; HTML simulation reached boss phase 2 with flash/sparks; Android APK rebuilt. Feature sheet: `docs/images/formations-boss-juice.png`.
