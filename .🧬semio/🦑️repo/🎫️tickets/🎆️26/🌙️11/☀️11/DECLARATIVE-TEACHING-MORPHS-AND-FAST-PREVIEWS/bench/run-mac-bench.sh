#!/usr/bin/env bash
# Usage: run-mac-bench.sh <base|live> <label> <script under 🎓️teaching> <scene> <extra run_scene args...>
# base = the pre-change snapshot (git archive ff42158b9733, read-only, in 🗑️generated/base-tree) with run_scene.py; live = this tree with run_scene_live.py (needs --profile). Run through `repo capacity run`.
set -u
T="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOT="$(cd "$T/../../../../../../.." && pwd)"
kind=$1 label=$2 script=$3 scene=$4
shift 4
# shellcheck disable=SC1091
source "$T/🗑️generated/native-env.sh"
export PYTHONUTF8=1 PYTHONIOENCODING=utf-8 PYTHONDONTWRITEBYTECODE=1 SEMIO_TEACHING_CACHE_DIR="$ROOT/.🧬semio/🎓️teaching/⚡️cache/fonts"
PY="$ROOT/.🧬semio/🎓️teaching/⚡️cache/python/bin/python"
out="$T/🗑️generated/bench-$label"
rm -rf "$out"; mkdir -p "$out"
if [ "$kind" = base ]; then
  export BENCH_ROOT="$T/🗑️generated/base-tree"; cd "$BENCH_ROOT" || exit 2
  "$PY" "$T/bench/run_scene.py" --script "$script" --scene "$scene" --out "$out" --label "$label" "$@" > "$out/run.log" 2>&1
else
  export BENCH_ROOT="$ROOT"; export SEMIO_TEACHING_LANGUAGE=en; cd "$ROOT" || exit 2
  "$PY" "$T/bench/run_scene_live.py" --script "$script" --scene "$scene" --out "$out" --label "$label" "$@" > "$out/run.log" 2>&1
fi
rc=$?
grep -a "\[DEBUG\] bench\|Traceback\|Error" "$out/run.log" | tail -5 | cut -c1-600
exit $rc
