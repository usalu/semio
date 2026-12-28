#!/bin/sh
# 🔁️ Repeats the draw library check as check-<n>.log while every failed unit was only refused for capacity; stops on a clean, real-error or unexplained round.
cd /Users/ueli/Documents/semio || exit 1
generated=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE/🗑️generated"
previous=$1
while [ -n "$2" ] && kill -0 "$2" 2>/dev/null; do sleep 5; done
capacity_only() {
  grep -q '^error\[' "$1" && return 1
  grep '^error' "$1" | grep -qv '^error: could not compile' && return 1
  failed=$(sed -n 's/^error: could not compile `\([^`]*\)`.*/\1/p' "$1" | sort -u | tr - _)
  [ -n "$failed" ] || { grep -q 'exit code 75' "$1"; return; }
  for unit in $failed; do grep -q "NOT RUN (capacity.*reached for $unit," "$1" || return 1; done
}
n=$previous
status=1
while capacity_only "$generated/check-$n.log"; do
  n=$((n + 1))
  SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --keep-going --lib -p "semio-s-artifact-draw-*" --manifest-path "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml" > "$generated/check-$n.log" 2>&1
  status=$?
  echo "EXIT=$status" >> "$generated/check-$n.log"
  [ $status = 0 ] && break
done
echo "STOPPED after check-$n (exit $status)"
