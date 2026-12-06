#!/bin/sh
# 🧭️ Runs the requested sourcing journeys in English and German, each under a host capacity grant, and writes per-journey logs.
# Usage: [SOURCING_URL=http://127.0.0.1:6081/] run-all-journeys.sh [journey editing history surfaces collaboration operations]
# @see ./journey-kit.ts
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
out="${JOURNEY_OUTPUT:-$here/🗑️generated/all-journeys}"
mkdir -p "$out" || exit 1
out=$(CDPATH= cd -- "$out" && pwd) || exit 1
bun=$(repo tools list | awk '/^bun[[:space:]]/{sub(/^[^[:space:]]+[[:space:]]+[^[:space:]]+[[:space:]]+[^[:space:]]+[[:space:]]+/,""); print; exit}')
[ -x "$bun" ] || exit 1
if { [ "${SOURCING_ACTIVATION_ACTION:-}" = refresh ] || [ "${SOURCING_ACTIVATION_ACTION:-}" = launch ]; }; then
  [ "$#" -eq 0 ] && [ "${LANGS:-en de}" = "en de" ] || { echo "Strict acceptance requires the full English and German suite" >&2; exit 2; }
  (set -C; : > "$out/summary.txt") || exit 1
  unset STEPS
  binding="$out/artifact-binding.json"
  "$bun" "$here/functional-artifact-binding.ts" init "$binding" || exit 1
else
  : > "$out/summary.txt"
fi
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
  if { [ "${SOURCING_ACTIVATION_ACTION:-}" = refresh ] || [ "${SOURCING_ACTIVATION_ACTION:-}" = launch ]; }; then
    if ! "$bun" "$here/functional-artifact-binding.ts" check "$binding"; then
      printf '%s boundary before failed\n' "$name" >> "$out/summary.txt"
      status=1
      continue
    fi
    printf '%s boundary before passed\n' "$name" >> "$out/summary.txt"
    if [ -e "$out/$name/$name.json" ] || [ -L "$out/$name/$name.json" ]; then
      printf '%s verdict already exists\n' "$name" >> "$out/summary.txt"
      status=1
      continue
    fi
  fi
  repo capacity run --memory="$mem" --cpu=2 -- env JOURNEY="$name" JOURNEY_ARTIFACTS="$out/$name" "$bun" "$here/$file.ts" ${LANGS:-en de} > "$out/$name.txt" 2>&1
  result=$?
  printf '%s exit %s\n' "$name" "$result" >> "$out/summary.txt"
  [ "$result" -eq 0 ] || status=1
  if { [ "${SOURCING_ACTIVATION_ACTION:-}" = refresh ] || [ "${SOURCING_ACTIVATION_ACTION:-}" = launch ]; }; then
    if ! "$bun" "$here/functional-artifact-binding.ts" check "$binding"; then
      printf '%s boundary after failed\n' "$name" >> "$out/summary.txt"
      status=1
    else
      printf '%s boundary after passed\n' "$name" >> "$out/summary.txt"
    fi
    if [ "$result" -eq 0 ]; then
      if "$bun" "$here/functional-artifact-binding.ts" verdicts "$out/$name/$name.json"; then
        printf '%s verdicts passed\n' "$name" >> "$out/summary.txt"
      else
        printf '%s verdicts failed\n' "$name" >> "$out/summary.txt"
        status=1
      fi
    fi
  fi
done
exit "$status"
