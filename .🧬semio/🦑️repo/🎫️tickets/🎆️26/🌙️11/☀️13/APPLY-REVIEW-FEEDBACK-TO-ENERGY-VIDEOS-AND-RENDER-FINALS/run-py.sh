#!/usr/bin/env bash
# Usage: run-py.sh <script.py> [args]  (macOS: same native environment as run-mac.sh; run through `repo capacity run`)
set -u
T="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; ROOT="$(cd "$T/../../../../../../.." && pwd)"; cd "$ROOT" || exit 2
OUT="$T/🗑️generated/py"; mkdir -p "$OUT"
source "$T/🗑️generated/native-env.sh"
P="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📦️packages/🐍️python"
export PYTHONUTF8=1 PYTHONIOENCODING=utf-8 PYTHONDONTWRITEBYTECODE=1 SEMIO_TEST_MANIM=1 SEMIO_TEACHING_LANGUAGE=en SEMIO_TEACHING_PROFILE="${SEMIO_TEACHING_PROFILE:-final}"
export UV_PROJECT_ENVIRONMENT="$ROOT/.🧬semio/🎓️teaching/⚡️cache/python" UV_BUILD_CONSTRAINT="$ROOT/$P/build-constraints.txt"
export SEMIO_TEACHING_CACHE_DIR="$ROOT/.🧬semio/🎓️teaching/⚡️cache/fonts" SEMIO_TEACHING_OUTPUT_ROOT="$OUT"
export SEMIO_TOOL_PYTHON="$UV_PROJECT_ENVIRONMENT/bin/python"
export PYTHONPATH="$ROOT"
exec uv run --project "$P" --python 3.12 --group test python "$@"
