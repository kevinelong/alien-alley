#!/usr/bin/env bash
# Fetch the exact upstream inputs this project was built from.
#
# Nothing here is committed to this repository: the 1994 archive and the
# QB64-PE port carry their own copyrights. Pinning the commits and checksums
# makes the build reproducible without re-hosting other people's work.
#
# Run from the repo root:  bash tools/fetch_upstream.sh
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p upstream

fetch_repo() { # url, dir, commit
  local url="$1" dir="$2" sha="$3"
  if [ -d "$dir/.git" ]; then
    echo "exists: $dir"
    return
  fi
  echo "cloning $url @ $sha"
  git init -q "$dir"
  git -C "$dir" remote add origin "$url"
  git -C "$dir" fetch -q --depth 1 origin "$sha"
  git -C "$dir" checkout -q FETCH_HEAD
}

fetch_repo https://github.com/a740g/Alien-Alley.git \
  upstream/a740g-Alien-Alley a6cbc26ca0b3c7760a96933670223f54f4325b54
fetch_repo https://github.com/kevinelong/Alien-Alley-64.git \
  upstream/kevinelong-Alien-Alley-64 04b42d516113e664c9dba128784d60c2e4c5523d
fetch_repo https://github.com/DualBrain/AlienAlleyQB64.git \
  upstream/DualBrain-AlienAlleyQB64 a31712573622c156ce68fed90d92989bdb52f489
fetch_repo https://github.com/tailscreatesstuff32/AlienAlleyQB64.git \
  upstream/tailscreatesstuff32-AlienAlleyQB64 86feecce794bad2fbb49b742cb970a761328de9c
fetch_repo https://github.com/gzwplato/AlienAlleyFB.git \
  upstream/gzwplato-AlienAlleyFB 648fe7202157055c1658c12fbf476dcc5c445fcb
fetch_repo https://github.com/kevinelong/AlienAlley.git \
  upstream/kevinelong-AlienAlley-java a8b492f766632112d356dfb89e263e0e431b426b

# The 1994 companion disk: Turbo C source, PCX art and the MIDI score.
mkdir -p upstream/original-1994
cd upstream/original-1994

expect() { # file, sha256
  echo "$2  $1" | sha256sum -c - >/dev/null
}

if [ ! -f source.zip ]; then
  curl -fsSL -o source.zip "http://www.droberts.com/pcgpex/source.zip"
fi
expect source.zip 05aaff611ba15adc8b12c1b1e5bed95f9969f005489855781a7da41797031712

if [ ! -f update.zip ]; then
  curl -fsSL -o update.zip "http://www.droberts.com/pcgpex/update.zip"
fi
expect update.zip c303d25cc3ace725230ae3cc86b1ebc593b855c2d22ad584b963306a3a27a5cf

[ -d source/gamesrc/GAMESRC ] || {
  unzip -oq source.zip -d source
  unzip -oq source/GAMESRC.ZIP -d source/gamesrc
}
[ -d source/digmidpk ] || unzip -oq source/DIGMIDPK.ZIP -d source/digmidpk
[ -d update ] || unzip -oq update.zip -d update

echo "done. run: python tools/convert_assets.py"
