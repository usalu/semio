#!/bin/zsh
# 🏃️ Runs one logged hub test invocation through the supported repo cargo path with a disk guard; usage: hub-run.sh <log> <cargo test args...>
L="$1"; shift
cd "/Users/ueli/Documents/semio/🌎️hub/🧩️compositions/🗄️stdio/📦️packages/🦀️rust" || exit 1
repo cargo --parallelism=2 --store=shared --configuration=prototype -- test "$@" > "$L" 2>&1 &
P=$!
while kill -0 $P 2>/dev/null; do
  F=$(df -g / | awk 'NR==2{print $4}')
  if [ "$F" -lt 3 ]; then kill $P; echo "DISK GUARD ABORT at ${F} GiB" >> "$L"; fi
  sleep 20
done
wait $P; echo "EXIT $?" >> "$L"
