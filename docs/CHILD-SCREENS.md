# Child screens — accuracy and grid coverage

Current in v0.11.0; child screens first shipped in v0.5.0.

The port originally jumped straight to the title and invented a "GAME OVER"
overlay. The 1994 program has a fuller flow. This page maps every child screen
to the original code and records how it is implemented in Rust and HTML.

## Flow

```text
intro page 1 ──> intro page 2 ──> title ──> play
                                    │         │
                                    │         ├─ score > 10th ──> name entry ──> title
                                    │         └─ otherwise ────────────────────> title
                                    └─ H ──> high scores ──any key──> title
```

The intro advances after 3 s per page or on Space/Enter. The title starts on
Space/Enter/K; `H` opens the scores. The scores screen returns on any key.
Death waits the original 1 s delay, then enters the name screen only if the
score beats the tenth entry; otherwise it returns to the title. There is no
invented game-over text screen.

## Source mapping

| 1994 (`ALIEN3.C`) | Rust | HTML |
| --- | --- | --- |
| `IntroCredits`, lines 630–702 | `State::Intro`, `draw_intro` | `state === 'intro'`, draw block |
| `TitlePage`, 703–740 | `State::Title`, title texture + prompt | title draw block |
| `DisplayHighScores`, 741–758 | `draw_high_scores(false)` | `drawHighScores(false)` |
| `DisplayHighScoreScreen`, 759–777 | `State::Scores` | `state === 'scores'` |
| `NewHighScore`, 778–861 | `begin_entry`, `State::Entry`, `commit_entry` | `beginEntry`, entry state |
| `DefaultHighScores`, 274–323 | `default_scores()` | `defaultScores()` |
| `LoadHighScores` / `SaveHighScores`, 324–384 | `load_scores` / `save_scores` | `loadHighScores` / `saveHighScores` |
| `Play` return path | death → entry or title | same |

## Details kept

* **Intro text**: "Coriolis Group Books" row 7, "Presents" row 10; then "A",
  "Dave Roberts", "Production" rows 7/10/13, color 4.
* **High scores**: title row 2, ten rows starting at row 7, title color 4,
  entries color 2; rank at column 4, name at column 8, score right-aligned at
  column 36. Names are 20 characters; entry text is color 9.
* **Defaults**: the ten presidents and scores 100 down to 10.
* **Qualification**: only a score strictly greater than the tenth entry is
  inserted; the list shifts down and truncates to ten.
* **Entry**: printable ASCII, 20-char limit, backspace, Enter saves; Esc
  abandons.
* **Persistence**: Rust writes `AAHSCORE.DAT` beside the executable in the
  original `%-20s %d` ten-line format; HTML uses `localStorage` key
  `alien-alley-highscores-v1`.
* **Music**: title/intro and play tracks as before; scores and entry use the
  end/fanfare track.

## Grid coverage

Rust draws the intro, title, table, cursor and prompts into the 320x200 render
target, so the grid shader masks them exactly like gameplay. HTML draws them on
the game canvas, under the grid overlay. Only the Rust version label is screen
space (window chrome), and the HTML page header is outside the canvas.

The 1 px gutters still land on the device lattice: `--grid-check` remains
`0` mismatches at 1280x800, 1600x1000 and 1920x1200.

## Screens

![Child screens, Rust and HTML](images/child-screens.png)

Solid chrome, grid off: [chrome-solid.png](images/chrome-solid.png).

Captures: `rust/shots/screens/` and `fidelity/grid/html-*.png`.

## Verification

* Text uses an original 8x8 OCR-A-style bitmap table (`assets/font/ocra8.bin`)
  approximated from the title art's lettering, with a 1px black outline and
  10px line pitch, so the grid cuts solid outlined pixels like the title art
  rather than anti-aliased strokes.
* Panels match the title art's sampled chrome: a 236 grey outer rim all
  around; middle ring top 184, left 200, bottom/right 184; inner bevel top/left
  168 and bottom/right 132 (light from the top-left); 1px chamfered corners;
  floating text with a +2/+2 black shadow (fitted to the PCX: 91% precision,
  100% recall of its black pixels) and a sampled vertical gold gradient
  (252,140,0 edge -> 252,252,0 centre -> 252,180,0 lower edge), no all-around
  outline, filled corners at the original ~3px radius with sampled dark dither accents,
  a hard black +2/+3 rounded drop
  shadow (no blur), the exact 50x20 blank red patch from the title PCX at
  (93,135) sampled randomly 1:1 into a 320x160 field (no tile seams), and balanced interior padding
  (8px generally, 6px for prompts, 3px for the title prompt constrained by the
  screen edge).
* Entry-mode keys are text only: `G`/`[`/`]` (Rust) and `G/H/J/L` (HTML) grid
  shortcuts are disabled while typing, so a name containing `g`, `h`, `j` or
  `l` no longer toggles the screen-door or backspace-adjacent state.
* Rust: screenshots with `--state intro|title|scores|entry`, grid on;
  `cargo test` round-trips the high-score file (`KEVIN 120` top, tenth 100);
  release `--grid-check` passes.
* HTML: full flow exercised in Chrome — intro timer reached title after 6.4 s;
  `S` opened scores; a qualifying 120 inserted an empty slot; typing `KEVIN`
  and Enter committed; `localStorage` held the updated ten-entry list; reload
  read it back. No console errors.
