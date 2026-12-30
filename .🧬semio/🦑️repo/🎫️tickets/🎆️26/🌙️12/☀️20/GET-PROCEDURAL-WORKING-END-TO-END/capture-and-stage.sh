#!/bin/bash
# 🎬️ Takes a base copy of the live tree, holds the named half-delivered folders at the version of an earlier complete capture, and stages a patch stack on it. Tries again every three minutes while a batch is half delivered. STAGE_FREEZE is passed on to stage-stack.sh, which cuts the undelivered import and export modules of that artifact out of the clone. Usage: capture-and-stage.sh <b|c|d> <earlier complete capture> [<held path>...]
set -u
ticket="$(cd "$(dirname "$0")" && pwd)"; root="$(cd "$ticket/../../../../../../.." && pwd)"; cd "$root" || exit 1
stack="$1"; good="$2"; shift 2; log="$ticket/🗑️generated/capture-$stack-base.log"; despite=(); for path in "$@"; do despite+=("--despite=$path"); done; [ -z "${STAGE_FREEZE:-}" ] || despite+=("--despite=$STAGE_FREEZE/🚪️io/")
for round in $(seq 1 20); do
  python3 "$ticket/check-from-capture.py" capture "${despite[@]}" > "$log" 2>&1 && break
  echo "$(date +%T) round $round: $(grep -E '^no capture|REFUSED|^the capture' "$log" | head -2 | tr '\n' ' ' | cut -c1-200) $(grep ' -> ' "$log" | cut -d/ -f1-4 | sort | uniq -c | tr '\n' ' ' | cut -c1-300)"
  if grep -q REFUSED "$log"; then grep REFUSED "$log" | sed -E 's/.*REFUSED ([^ ]+) .*/\1/' | sort -u | while read -r workspace; do SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- update --workspace --manifest-path "$root/$workspace/Cargo.toml" > "$log.lock" 2>&1 < /dev/null; echo "lock $workspace exit $?"; done; else sleep 180; fi
  [ "$round" = 20 ] && exit 1
done
base="$(python3 "$ticket/check-from-capture.py" root)"; echo "base $base $(date +%T)"
if [ $# -gt 0 ]; then held="$("$ticket/hold-folders.sh" "$base" "$good" "$@")" || exit 1; base="$(echo "$held" | tail -1 | sed -E 's/.*"root":"([^"]+)".*/\1/')"; echo "held $base"; fi
"$ticket/stage-stack.sh" "$stack" "$base" 2> "$ticket/🗑️generated/stage-$stack.err" || { tail -15 "$ticket/🗑️generated/stage-$stack.err" | cut -c1-400; exit 1; }
echo "staged $(date +%T)"
