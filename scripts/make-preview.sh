#!/usr/bin/env bash
# Rebuilds docs/assets/preview.gif from deterministic UI snapshots (no screen recording).
set -euo pipefail
cd "$(dirname "$0")/.."
rm -rf docs/assets/frames
cargo test -p probe generate_preview_frames -- --test-threads=1
ffmpeg -y -loglevel error -framerate 8 -i 'docs/assets/frames/f%03d-tiny-skia.png' \
  -vf "scale=960:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=96[p];[b][p]paletteuse=dither=none" \
  docs/assets/preview.gif
rm -rf docs/assets/frames
cp docs/screenshots/workbench-en-blueprint-tiny-skia.png docs/screenshots/hero.png
# Social card: the English blueprint capture, cropped to 1200x630.
ffmpeg -y -loglevel error -i docs/screenshots/workbench-en-blueprint-tiny-skia.png \
  -vf "scale=1200:-1:flags=lanczos,crop=1200:630:0:0" site/og.png
ls -l docs/assets/preview.gif site/og.png
