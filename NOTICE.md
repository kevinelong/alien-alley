# Third-party notices and provenance

This repository reimplements *Alien Alley* (1994). The new Rust and HTML code,
the conversion tools and the documentation are licensed FSL-1.1-MIT (see
`LICENSE.md`). **That licence does not cover the game itself.** The material
below keeps its own copyright and terms.

## The original game (1994)

*Alien Alley*, release 1.0, 13 November 1994, distributed with the book
*PC Game Programming Explorer* by Dave Roberts (Coriolis Group Books).

| Role | Credit |
| --- | --- |
| Programming | David G. Roberts |
| Graphics | Kevin Long |
| MIDI music | James J. Black |
| Sound effects | David G. Roberts |

The game and the companion-disk material were released as freeware, and the
book's publication covers the code and art supplied with it. Credits remain
with the authors above and are reproduced on the title page and in this
repository. The original companion disk is still published at
<http://www.droberts.com/pcgpex/source.zip> and
<http://www.droberts.com/pcgpex/update.zip>.

Pinned inputs used to build the converted assets:

| File | SHA-256 |
| --- | --- |
| `source.zip` | `05aaff611ba15adc8b12c1b1e5bed95f9969f005489855781a7da41797031712` |
| `update.zip` | `c303d25cc3ace725230ae3cc86b1ebc593b855c2d22ad584b963306a3a27a5cf` |

## QB64-PE port (2026)

The re-cut sprite set, 16-bit WAV sound effects and track naming come from
Samuel Gomes's QB64-PE port:

<https://github.com/a740g/Alien-Alley> (commit
`a6cbc26ca0b3c7760a96933670223f54f4325b54`)

Its licence is MIT, reproduced verbatim:

```
MIT License

Copyright (c) 2026 Samuel Gomes

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

The port's own README states that the original assets and code remain the
property of their respective copyright holders, so its MIT licence covers the
port's code, not the 1994 art or music.

## Converted assets in this repository

`assets/` and the payloads inside `alien-alley.html` and the Rust binary are
derived from the originals above:

* **PNG art** — decoded from the 1994 PCX files and, for the re-cut frames,
  from Samuel Gomes's port. Palette index 0 becomes alpha only where the
  original blitter treated it as transparent (`BITBLT.C`). No colour is
  changed.
* **WAV effects** — the port's 11 kHz 16-bit mono files; the 1994 `.8` raw
  samples have the same frame counts (5334 and 2207).
* **Ogg music** — the three MIDI tracks rendered offline with FluidSynth and
  the FluidR3 GM soundfont, loudness-normalised and encoded with ffmpeg.
  The composition remains © James J. Black; the rendering is a performance of
  it.

Tooling used for the render, not distributed here:

* FluidSynth — LGPL-2.1-or-later.
* FluidR3_GM.sf2 by Frank Wen — released under the MIT licence (as shipped in
  Debian's `fluid-soundfont-gm`).
* ffmpeg with libvorbis — LGPL/GPL depending on build.

## Bitmap font

`assets/font/ocr-a-style bitmap.bin` is the 8x8 bitmap font by Daniel Hepper
(<https://github.com/dhepper/ocr-a-style bitmap>), released into the public domain, based
on Marcel Sondaar's ocr-a-style bitmap. Bit 0 is the leftmost pixel of each row.

## Upstream repositories are fetched, not committed

`upstream/` is git-ignored. `tools/fetch_upstream.sh` clones the exact commits
and downloads the original archive with checksum verification. This keeps
other people's archives in their own repositories instead of re-hosting them
here; it does not change the copyright status of the derived assets.

## Redistribution

The game and its companion-disk material are freeware, so redistribution is
permitted. The one obligation that survives freeware release is attribution:
keep the credits for David G. Roberts (programming, sound effects), Kevin Long
(graphics) and James J. Black (music). The QB64-PE port keeps its MIT notice
above. Nothing in this repository's FSL licence applies to the 1994 material.

* **`assets/gfx/qb64/panel-red.png`** is a 50x20 blank red patch cropped
  verbatim from the title art (`title.pcx`, offset 93,135); it contains only
  the original red dither pixels, no text, chrome or shadow. At runtime it is
  sampled randomly at 1:1 into a 320x160 field, so the panel does not tile.
