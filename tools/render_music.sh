#!/usr/bin/env bash
# Render the three 1994 MIDI tracks to Ogg Vorbis for the Rust build.
# Requires: fluidsynth + a General MIDI soundfont (Debian package
# fluid-soundfont-gm provides /usr/share/sounds/sf2/FluidR3_GM.sf2, 148 MB)
# and ffmpeg. Run inside WSL from the repo root:
#   bash tools/render_music.sh
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SF2="${SF2:-/usr/share/sounds/sf2/FluidR3_GM.sf2}"
OUT="$ROOT/assets/audio/music"
TMP="$(mktemp -d)"
mkdir -p "$OUT"
for mid in "$ROOT"/assets/audio/midi/*.mid; do
  name="$(basename "${mid%.mid}")"
  fluidsynth -ni -g 0.5 -r 44100 -F "$TMP/$name.wav" "$SF2" "$mid" >/dev/null
  ffmpeg -hide_banner -loglevel error -y -i "$TMP/$name.wav" \
    -af "loudnorm=I=-18:TP=-2:LRA=11" -ar 44100 \
    -c:a libvorbis -q:a 5 "$OUT/$name.ogg"
  printf '%s -> %s.ogg (%s)\n' "$name" "$OUT" "$(du -h "$OUT/$name.ogg" | cut -f1)"
done
rm -rf "$TMP"
