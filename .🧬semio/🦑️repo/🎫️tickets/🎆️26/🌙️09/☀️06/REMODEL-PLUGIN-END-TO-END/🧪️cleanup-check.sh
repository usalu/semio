#!/bin/sh
# 🧪️ Runs the unit cache cleanup of one repo program on two small test stores and prints how many of 40 sound entries survive: 40 and 40 are right. Usage (repo root): sh <this file> <repo program>
program="$1"; ticket="$(cd "$(dirname "$0")" && pwd)"; copy="$HOME/.rb/pg"
bun=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
[ -x "$program" ] || { echo "no program: $program"; exit 2; }
result=0
for form in raw packed; do
  work="$(mktemp -d "${TMPDIR:-/tmp}/cleanup-check.XXXXXX")" || exit 2
  mkdir -p "$work/u"
  SEMIO_CAS_ROOT="$work/cas" "$bun" "$ticket/🧪️cleanup-store.ts" "$work/cas" "$work/u" "$form" || exit 2
  (cd "$copy" && SEMIO_CAS_ROOT="$work/cas" SEMIO_WORKSPACE_ROOT="$copy" SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off "$program" cache gc --area=cargo-unit-hashes --store="$work/u" --bytes) > "$work/log" 2>&1
  code=$?
  kept=$(find "$work/u/e" -name '*.json' | wc -l | tr -d ' ')
  echo "$form: exit $code, $kept of 40 entries kept, $(grep -c '^bytes=' "$work/log") bytes line"
  { [ "$code" = 0 ] && [ "$kept" = 40 ] && grep -q '^bytes=' "$work/log"; } || { result=1; tail -4 "$work/log" | cut -c1-300; }
done
exit $result
