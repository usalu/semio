#!/usr/bin/env bash
# Render the first animations of a fundamentals beat (BEAT, default the kilowatt-hour scene) and extract review frames.
# usage: render-frames.sh <last-animation-index> <time> [<time> ...]
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../../../../../.." && pwd)"
TICKET="$(cd "$(dirname "$0")" && pwd)"
GEN="$TICKET/🗑️generated"
SCENE="$ROOT/🎓️teaching/🏛️architecture/⚡️energy/🧲️physics/🎬️clip/🧲️fundamentals/🐍️.py"
PY="$ROOT/.🧬semio/🎓️teaching/⚡️cache/python/bin/python"
LAST="$1"; shift
mkdir -p "$GEN"
cd "$ROOT"
SEMIO_TEACHING_LANGUAGE=de SEMIO_TEACHING_PROFILE=preview SEMIO_TEACHING_AUDIENCE=speaker \
SEMIO_TEACHING_OUTPUT_ROOT="$GEN/out" LAYOUT_CHECK=1 PYTHONWARNINGS=ignore \
  "$PY" -m manim -q${QUALITY:-m} --disable_caching --media_dir "$GEN/media" -n "0,$LAST" "$SCENE" ${BEAT:-Beat2_EnergieImAlltag} \
  > "$GEN/render.log" 2>&1 || { tail -40 "$GEN/render.log"; exit 1; }
MP4="$(find "$GEN/media" -name "${BEAT:-Beat2_EnergieImAlltag}.mp4" | head -1)"
echo "video: $MP4"
for t in "$@"; do ffmpeg -loglevel error -y -ss "$t" -i "$MP4" -frames:v 1 "$GEN/frame_${t}.png"; echo "frame_${t}.png"; done
