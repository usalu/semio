#!/bin/zsh
# 🚦 Runs the xlsx Rust gate only on a quiet host (no wasm rebuild or browser e2e of this ticket running) and retries a run the warden killed, up to 3 attempts.
# Usage: claude-gate-quiet.sh <name>   writes 🗑️generated/coordinator/<name>-<attempt>.log and <name>.result
T=${0:A:h}; R=/Users/ueli/Documents/semio; D=$T/🗑️generated/coordinator; mkdir -p $D; N=${1:?name}
busy() { [ -d $T/🗑️generated/wasm.lock ] || pgrep -f '/bun [^ ]*e2e-[a-z]+\.ts ' > /dev/null || pgrep -f '^/bin/zsh [^ ]*details-rebuild-publish' > /dev/null; }
for a in 1 2 3; do
  while busy; do sleep 30; done
  L=$D/$N-$a.log
  (cd $R && repo run @semio-tech/stdio-xlsx-rs:test --lang=en --output=stream) > $L 2>&1; code=$?
  echo "exit=$code" >> $L
  sed 's/\x1b\[[0-9;]*m//g' $L | grep -qE 'host memory warden|\[warden\] cancelled|SIGKILL|was killed by' || { print -r -- "attempt=$a exit=$code log=$L" > $D/$N.result; exit $code; }
done
print -r -- "attempt=3 exit=$code log=$L killed" > $D/$N.result; exit $code
