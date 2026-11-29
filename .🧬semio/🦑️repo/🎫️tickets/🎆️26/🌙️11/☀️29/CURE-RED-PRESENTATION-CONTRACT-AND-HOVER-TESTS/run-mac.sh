#!/usr/bin/env bash
# Setup once (writes the native library environment, downloads nothing the repo has not pinned): mkdir -p 🗑️generated && repo tools exec --light bun -- native-env.ts > 🗑️generated/native-env.sh
# Usage: RUN_NAME=<n> run-mac.sh <unittest module>...   (macOS: native env from native-env.ts, absolute paths; run through `repo capacity run`)
set -u
T="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$T/../../../../../../.." && pwd)"
NAME="${RUN_NAME:-shared}"
cd "$ROOT" || exit 2
OUT="$T/🗑️generated/tests-$NAME"; mkdir -p "$OUT"
# shellcheck disable=SC1091
source "$T/🗑️generated/native-env.sh"
P="🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/📦️packages/🐍️python"
export PYTHONUTF8=1 PYTHONIOENCODING=utf-8 PYTHONDONTWRITEBYTECODE=1 SEMIO_TEST_MANIM=1 SEMIO_TEACHING_LANGUAGE=en SEMIO_TEACHING_PROFILE="${SEMIO_TEACHING_PROFILE:-final}"
export UV_PROJECT_ENVIRONMENT="$ROOT/.🧬semio/🎓️teaching/⚡️cache/python" UV_BUILD_CONSTRAINT="$ROOT/$P/build-constraints.txt"
export SEMIO_TEACHING_CACHE_DIR="$ROOT/.🧬semio/🎓️teaching/⚡️cache/fonts" SEMIO_TEACHING_OUTPUT_ROOT="$OUT"
export SEMIO_TOOL_PYTHON="$UV_PROJECT_ENVIRONMENT/bin/python"
uv run --project "$P" --python 3.12 --group test python -m unittest ${UNITTEST_ARGS:-} "$@" > "$OUT/last.log" 2>&1
rc=$?; tail -${TAIL:-15} "$OUT/last.log"; exit $rc
