#!/usr/bin/env bash
# Usage: [PROFILE=preview|final] render-mac.sh <language> <video-id[,video-id...]> <output-root-name> [audience] [jobs]   (macOS: native env from native-env.ts; run through `repo capacity run`)
# Setup once: repo tools exec --light bun -- native-env.ts > 🗑️generated/native-env.sh
set -u
T="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; ROOT="$(cd "$T/../../../../../../.." && pwd)"; cd "$ROOT" || exit 2
PROFILE="${PROFILE:-final}"; LANG_="$1"; VIDEO="$2"; NAME="$3"; AUD="${4:-}"; JOBS="${5:-2}"
G="$T/🗑️generated/render-$NAME"; mkdir -p "$G"
source "$T/🗑️generated/native-env.sh"
P="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📦️packages/🐍️python"
CACHE="$ROOT/.🧬semio/🎓️teaching/⚡️cache"
export PYTHONUTF8=1 PYTHONIOENCODING=utf-8 PYTHONDONTWRITEBYTECODE=1
export UV_PROJECT_ENVIRONMENT="$CACHE/python" UV_BUILD_CONSTRAINT="$ROOT/$P/build-constraints.txt"
export SEMIO_TEACHING_CACHE_DIR="$CACHE/fonts" SEMIO_TEACHING_OUTPUT_ROOT="$CACHE/$NAME"
[ -n "${STAFFAGE_SNAPSHOT:-}" ] && export SEMIO_STAFFAGE_SOURCES="$STAFFAGE_SNAPSHOT"
export SEMIO_TOOL_PYTHON="$UV_PROJECT_ENVIRONMENT/bin/python" SEMIO_TEACHING_LANGUAGE="$LANG_" SEMIO_TEACHING_PROFILE="$PROFILE"
ARGS=(--language "$LANG_" --profile "$PROFILE" --jobs "$JOBS" --no-play --output-root "$CACHE/$NAME" --log-output)
for v in ${VIDEO//,/ }; do ARGS+=(--video "$v"); done
[ -n "$AUD" ] && ARGS+=(--audience "$AUD")
for i in 1 2 3 4 5 6 7 8 9 10 11 12; do
  uv run --project "$P" --python 3.12 python "🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/🎬️clip/🖌️render/🐍️.py" "${ARGS[@]}" > "$G/$VIDEO.$LANG_.${AUD:-both}.$i.log" 2>&1
  code=$?; echo "$VIDEO $LANG_ ${AUD:-both} try $i exit $code $(date +%H:%M)" >> "$G/status.txt"
  [ $code -eq 0 ] && exit 0
  tr '\r' '\n' < "$G/$VIDEO.$LANG_.${AUD:-both}.$i.log" | grep -a -q "changed while\|changed during\|tools', 'exec'" || exit $code
done
exit 1
