#!/bin/sh
cd /Users/ueli/Documents/semio
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/🗑️generated"
D="🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard"
mkdir -p "$G"
run() {
  n=0
  while [ $n -lt 15 ]; do
    repo test-file -- "$2" > "$G/$1.log" 2>&1; c=$?
    if [ $c -ne 0 ] && grep -q "partition group is available\|NOT RUN\|capacity\|front door did not start\|SEMIO_INSTALLED_DRIFT\|Source binding required\|not promoted" "$G/$1.log" && [ $c -ne 1 -o $n -lt 3 ]; then n=$((n+1)); sleep 60; else break; fi
  done
  echo "exit $c" >> "$G/$1.log"
}
run ms "🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🦀️.rs"
run daemon "$D/🌀️daemon/🦀️.rs"
run laws "$D/🌀️daemon/🧪️tests/🏛️laws/🦀️.rs"
run plane "$D/🖥️terminal/🗂️plane/📥️read/🦀️.rs"
run cli "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🦀️.rs"
echo done > "$G/all.done"
