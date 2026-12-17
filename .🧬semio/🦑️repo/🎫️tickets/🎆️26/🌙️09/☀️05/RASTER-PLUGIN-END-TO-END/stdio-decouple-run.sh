#!/bin/sh
cd "$(dirname "$0")/../../../../../../.." || exit 1
D=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END"
M="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/📦️packages/🦀️rust/Cargo.toml"
name="$1"; shift
log="$D/🗑️generated/$name.log"
n=0
while :; do
  n=$((n+1))
  while pgrep -x cargo >/dev/null; do sleep 10; done
  repo cargo --store=shared --configuration=prototype --parallelism=1 -- "$@" --manifest-path "$M" > "$log" 2>&1
  rc=$?
  if [ $rc -ne 0 ] && grep -q "needs at least\|No space left\|critical below\|Cannot find module\|does not match the checkout" "$log" && [ $n -lt 90 ]; then sleep 30; continue; fi
  echo "done $rc attempts $n" >> "$log"
  break
done
