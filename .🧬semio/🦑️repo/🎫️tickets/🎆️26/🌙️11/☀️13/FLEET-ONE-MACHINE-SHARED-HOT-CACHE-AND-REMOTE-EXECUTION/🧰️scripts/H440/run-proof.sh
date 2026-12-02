#!/bin/sh
# usage: run-proof.sh <log>   rebuilds the overlay and runs the touched test files one after another at nice 10
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
F="🧰️framework"; RB="$F/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"; SW="$F/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"; HC="$F/🔨️modules/🏃️process/🏗️build/🌡️host-capacity"
nice -n 10 python3 "$T/🧰️scripts/H440/proof.py"
cd /Users/ueli/semio-wave-sp/1201/H440/ov || exit 1
run(){ echo "=== $*"; nice -n 10 bun test "$@" --timeout 180000 2>&1 | grep -v "^$" | tail -40; }
run "./$RB/🚧️limits/🧪️tests/🐞️probes/🟦️.ts"
run "./$F/🔨️modules/🏃️process/🏗️build/🧽️scratch-tree/🧪️tests/🟦️.ts"
run "./$HC/🛡️warden/🧪️tests/🟦️.ts"
run "./$SW/🔁️replica/🧪️tests/🛟️boot.ts" -t "memory release|scratch tree"
run "./$RB/🏡️resident/🧪️tests/🔭️watch/🟦️.ts"
echo "=== all done"
