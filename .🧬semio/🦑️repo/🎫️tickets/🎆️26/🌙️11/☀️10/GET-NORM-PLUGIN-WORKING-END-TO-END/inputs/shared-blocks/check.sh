#!/bin/sh
ROOT="$(git -C "$(dirname "$0")" rev-parse --show-toplevel)" || exit 1
if [ -z "$INNER" ]; then
  exec env INNER=1 repo capacity run --memory=${MEM:-3072} --cpu=${CPU:-4} -- "$0" "$@"
fi
N="$ROOT/✏️s/🔌️plugins/📕️norm"
rc=0
for ws in "$N" "$N"/🗿️artifacts/*/; do
  PK=$(grep -rh --include=Cargo.toml -E '^name = "semio-s-(artifact-norm-[a-z0-9]+-(editor|viewer)|plugin-norm-app-surface)"' "$ws" | sed 's/name = //;s/"//g' | sort -u)
  [ -n "$PK" ] || continue
  [ -z "$ONLY" ] || echo " $ONLY " | grep -q " $(basename "$ws" | sed 's/^[^a-z]*//') " || continue
  [ "$ws" = "$N" ] && PK=$(echo "$PK" | grep app-surface)
  echo "=== WS $(basename "$ws") :: $(echo $PK)"
  O="$(dirname "$0")/attempt.out"
  for attempt in 1 2 3; do
    (cd "$ws" && repo cargo --store=shared --configuration=prototype -- ${CMD:-check --tests} $(echo "$PK" | sed 's/^/-p /') ${EXTRA:-}) > "$O" 2>&1
    r=$?; cat "$O"
    if grep -q "cannot start natively" "$O"; then echo "=== REINSTALL $(basename "$ws")"; (cd "$ROOT" && repo run repo-mcp:install > "$O.install" 2>&1) || { grep -v '^\[script\] {' "$O.install" | grep -E "exceeds|failed|^error|unavailable" | head -5; break; }; continue; fi
    grep -q "(never executed)" "$O" && [ $r != 0 ] && { echo "=== RETRY $(basename "$ws")"; continue; }
    break
  done
  echo "=== EXIT $(basename "$ws") $r"; [ $r = 0 ] || rc=$r
done
exit $rc
