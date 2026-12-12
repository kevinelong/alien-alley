# Deep visual audit - v0.11.1 → v0.11.2

Date: 2026-12-12. Scope: Rust desktop, HTML and Android gameplay at the two
shipping presentation scales. Evidence matrix:
`docs/images/visual-audit-matrix.png`.

![Visual audit matrix](images/visual-audit-matrix.png)

![Visual fixes before and after](images/visual-fixes-before-after.png)

## Method

- Captured Pincer and boss-phase-2 states at **1280x800 (4x)** and **960x600
  (3x)** for Rust and HTML.
- Captured the HTML phase flash at its peak by freezing update so the measured
  frame is comparable to Rust's peak-flash frame.
- Included Android title/play captures from the API 33 emulator.
- Measured mean RGB, luminance, luminance standard deviation and red-minus-green;
  checked native overlay/sprite bounds against each other.
- Static captures cannot prove hit-stop duration or motion smoothness; those are
  covered by regression tests and the recorded planet/boss pass.

## Measurements

| Frame | Mean RGB | Luminance | Lum. std | Red-minus-green |
| --- | --- | ---: | ---: | ---: |
| Rust boss2 flash 1280 | 63.1, 18.8, 10.7 | 30.9 | 35.8 | 44.2 |
| HTML boss2 flash 1280 | 71.4, 21.6, 12.2 | 35.1 | 37.7 | 49.8 |
| Rust boss2 flash 960 | 70.1, 22.2, 12.6 | 35.0 | 46.2 | 47.9 |
| HTML boss2 flash 960 | 74.7, 24.1, 13.3 | 37.4 | 47.9 | 50.6 |

The peak flash is closely matched between Rust and HTML; the difference is a few
RGB points from tone mapping/capture timing, not a palette divergence.

## Findings

| # | Finding | Evidence | Severity | Recommendation |
| --- | --- | --- | --- | --- |
| 1 | Phase-2 flash overwhelms playfield detail | 45% red overlay for 0.2 s; playfield mean red rises to ~70, red-green ~50. Gold boss, orange bar and fan bolts lose separation, especially at 960. | Medium | Reduce alpha to 0.25-0.30 and duration to ~0.12 s, or use an edge vignette rather than a full wash. Keep the short hit-stop. |
| 2 | `ENRAGED` sits on the boss | Native text box x=132..188, y=78..86; boss sprite box x=128..192, y=29..91. The text is fully inside the boss silhouette, gold-on-gold. | Medium | Move the label below the boss-wave card (y≈120) or fold it into the boss bar area with a black backing. |
| 3 | Wave banner overlaps the hero and entry ships | Normal banner y=64..79; hero sprite y=69..100, x=144..176. Overlap is 32x10 native pixels (~50% of hero width) for 1.8 s; Pincer label also crosses entry ships. | Low-Medium | Move normal wave banners to y≈24, or fade the banner after ~0.8 s. Keep boss-wave banner at y=100. |
| 4 | Pincer's first group reads as three ships at 960 | Slot 2 enters at y=-36, so it is off-screen when the first four are captured; only the left/right pair is immediately legible. | Low | Stagger entry y in a shallower range (-8 to -24) or spawn the first Pincer pair together. |
| 5 | Boss silhouette lacks unique identity | The commander is a 2x Bomber; phase state is communicated by bar color and ENRAGED, not silhouette. | Medium (design) | Add a command-ship sprite with pods/antennae, reusing the generated art vocabulary. |
| 6 | Boss bar/combo/toast stacking | Bar x=60..260 y=2..7; combo x=4..~44 y=3..16; boss pickup toast x centered y=10..25. No overlap. | Pass | - |
| 7 | 960 text and HUD readability | 8x8 bitmap text becomes 24 px at 3x; HUD, score and shield bar remain uncropped. | Pass | - |
| 8 | Flash vs HUD | The flash is drawn inside the 320x200 playfield before the HUD; HUD stays legible. | Pass | - |
| 9 | Android framing | 16:10 content is letterboxed in the 2340x1080 emulator; nav bar is outside the game; title/play remain readable. | Pass | - |
| 10 | Sparks | 1 native pixel renders as 3-4 physical pixels; visible without breaking the screen-door lattice. | Pass | - |

## Regression results

- Rust: **11/11** tests.
- HTML headless browser: **11/11** tests.
- Android APK: version/package/ABI/native-library/signature check passes.
- Full suite: `python tools/run_regressions.py`.

## Verdict

Resolved in v0.11.2: flash is now 0.28 alpha / 0.14 s (red-minus-green fell from
47.9 to 34.8 at 960 and 44.2 to 30.3 at 1280); ENRAGED moved to y=120; normal
wave banners moved to y=24; the boss uses the distinct generated Elite command
ship. Before/after: `docs/images/visual-fixes-before-after.png`.
