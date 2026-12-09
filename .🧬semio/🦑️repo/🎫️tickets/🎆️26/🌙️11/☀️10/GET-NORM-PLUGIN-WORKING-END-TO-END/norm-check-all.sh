#!/bin/sh
ROOT="$(git -C "$(dirname "$0")" rev-parse --show-toplevel)" || exit 1
N="$ROOT/✏️s/🔌️plugins/📕️norm"
rc=0
for ws in "$N" "$N"/🗿️artifacts/*/; do
  PK=$(grep -rh --include=Cargo.toml -E '^name = "semio-s-(artifact-norm-[a-z0-9]+-(editor|viewer)|plugin-norm-app-surface)"' "$ws" | sed 's/name = //;s/"//g' | sort -u)
  [ -n "$PK" ] || continue
  [ -z "$ONLY" ] || echo " $ONLY " | grep -q " $(basename "$ws" | sed 's/^[^a-z]*//') " || continue
  [ "$ws" = "$N" ] && PK=$(echo "$PK" | grep app-surface)
  echo "=== WS $(basename "$ws") :: $(echo $PK)"
  [ -z "$GC" ] || (cd "$ROOT" && repo cache gc --reclaim=$GC > /dev/null 2>&1)
  O="$(dirname "$0")/🗑️generated/coord/attempt.$$.out"
  for attempt in 1 2 3 4 5; do
    (cd "$ws" && repo cargo --store=shared --configuration=prototype ${PAR:+--parallelism=$PAR} -- ${CMD:-check --tests} $(echo "$PK" | sed 's/^/-p /') ${EXTRA:-}) > "$O" 2>&1
    r=$?; cat "$O"
    if grep -q "cannot start natively" "$O"; then echo "=== REINSTALL $(basename "$ws")"; (cd "$ROOT" && repo run repo-mcp:install > "$O.install" 2>&1) || { grep -v '^\[script\] {' "$O.install" | grep -E "exceeds|failed|^error|unavailable" | head -5; break; }; continue; fi
    grep -q "(never executed)" "$O" && [ $r != 0 ] && { echo "=== RETRY $(basename "$ws")"; continue; }
    grep -q "NOT RUN (capacity" "$O" && [ $r != 0 ] && { echo "=== RETRY $(basename "$ws") capacity"; sleep 90; continue; }
    break
  done
  echo "=== EXIT $(basename "$ws") $r"; [ $r = 0 ] || rc=$r
done
exit $rc
