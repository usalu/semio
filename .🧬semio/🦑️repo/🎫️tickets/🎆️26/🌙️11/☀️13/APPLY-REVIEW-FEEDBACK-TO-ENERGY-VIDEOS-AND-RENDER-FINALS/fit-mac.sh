#!/usr/bin/env bash
# Usage: TTS_BACKEND=system speech-mac.sh <language> <video-id[,video-id...]> <output-root-name>   (macOS: native env; run through `repo capacity run`)
set -u
T="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; ROOT="$(cd "$T/../../../../../../.." && pwd)"; cd "$ROOT" || exit 2
LANG_="$1"; VIDEO="$2"; NAME="$3"
G="$T/🗑️generated/fit-$NAME"; mkdir -p "$G"
source "$T/🗑️generated/native-env.sh"
P="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📦️packages/🐍️python"
CACHE="$ROOT/.🧬semio/🎓️teaching/⚡️cache"
export PYTHONUTF8=1 PYTHONIOENCODING=utf-8 PYTHONDONTWRITEBYTECODE=1
export UV_PROJECT_ENVIRONMENT="$CACHE/python" UV_BUILD_CONSTRAINT="$ROOT/$P/build-constraints.txt"
export SEMIO_TEACHING_CACHE_DIR="$CACHE/fonts" SEMIO_TEACHING_OUTPUT_ROOT="$CACHE/$NAME"
export SEMIO_TOOL_PYTHON="$UV_PROJECT_ENVIRONMENT/bin/python" SEMIO_TEACHING_LANGUAGE="$LANG_"
ARGS=(--language "$LANG_" --output-root "$CACHE/$NAME" --fit "$CACHE/$NAME/final/$LANG_/${FIT_AUDIENCE:-spectator}")
for v in ${VIDEO//,/ }; do ARGS+=(--video "$v"); done
uv run --project "$P" --python 3.12 python "🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/🔊️speech/🎙️synthesize/🐍️.py" "${ARGS[@]}" 2>&1 | tee "$G/$LANG_.fit.log"
exit "${PIPESTATUS[0]}"
