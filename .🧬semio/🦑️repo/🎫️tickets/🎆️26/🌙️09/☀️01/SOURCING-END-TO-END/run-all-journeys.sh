#!/bin/sh
# 🧭️ Runs the requested sourcing journeys in English and German, each under a host capacity grant, and writes per-journey logs.
# Usage: [SOURCING_URL=http://127.0.0.1:6081/] run-all-journeys.sh [journey editing history surfaces collaboration operations]
# @see ./journey-kit.ts
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
out="${JOURNEY_OUTPUT:-$here/🗑️generated/all-journeys}"
mkdir -p "$out" || exit 1
out=$(CDPATH= cd -- "$out" && pwd) || exit 1
: > "$out/summary.txt"
bun=$(repo tools list | awk '/^bun[[:space:]]/{sub(/^[^[:space:]]+[[:space:]]+[^[:space:]]+[[:space:]]+[^[:space:]]+[[:space:]]+/,""); print; exit}')
[ -x "$bun" ] || exit 1
[ "$#" -gt 0 ] || set -- journey editing history surfaces collaboration operations
status=0
for name do
  mem=${JOURNEY_MEMORY:-3072}
  case "$name" in
    journey) file=sourcing-journey ;;
    history) file=journey-history; mem=${HISTORY_MEMORY:-4096} ;;
    editing|surfaces|collaboration|operations) file=journey-$name ;;
    *) echo "Unknown sourcing journey $name" >&2; exit 2 ;;
  esac
  repo capacity run --memory="$mem" --cpu=2 -- env JOURNEY="$name" JOURNEY_ARTIFACTS="$out/$name" "$bun" "$here/$file.ts" ${LANGS:-en de} > "$out/$name.txt" 2>&1
  result=$?
  printf '%s exit %s\n' "$name" "$result" >> "$out/summary.txt"
  [ "$result" -eq 0 ] || status=1
done
exit "$status"
