#!/bin/bash
# ⏳️ Within four hours: refreshes the locks of the release tree in the BUILD agent's "SLOT site build" pause, waits until both readers are done (read-check-a.done and read-check-b.done), measures the crate limits, refreshes the locks again when a Cargo.toml changed since, seals and holds the tree, writes its path to coordination-1222.md, and offers the check to the fleet every 30 minutes until a worker takes it or the local check starts. Usage: seal-and-retry.sh
set -u
here="$(cd "$(dirname "$0")" && pwd)"; ticket="$(dirname "$here")"; out="$ticket/🗑️generated/second-build"; tree="$(cat "$here/release27.txt")"
deadline=$(( $(date +%s) + 14400 )); locked="$out/release27-locked.stamp"; rm -f "$locked"
slot() { grep 'SLOT site build' "$ticket/coordination-1222.md" | grep -qv 'stack:'; }
read_done() { [ -e "$here/read-check-a.done" ] && [ -e "$here/read-check-b.done" ]; }
refresh() {
  echo "locks start $(date +%T)"; touch "$locked.new"
  bash "$here/release27-locks.sh" | tee "$out/release27-locks.out"
  ! grep -q FAILED "$out/release27-locks.out" || { echo "STOP: a lock failed"; exit 1; }
  mv "$locked.new" "$locked"
}
until slot || read_done; do [ "$(date +%s)" -lt "$deadline" ] || { echo "STOP: waited four hours"; exit 1; }; sleep 10; done
refresh
until read_done; do [ "$(date +%s)" -lt "$deadline" ] || { echo "STOP: readers not done after four hours"; exit 1; }; sleep 10; done
[ -z "$(find "$tree" -name Cargo.toml -newer "$locked" -not -path '*/node_modules/*' -not -path '*/.cache/*' -print | head -1)" ] || refresh
python3 -I "$here/lock-limits.py" "$tree" > "$out/lock-limits.log" 2>&1; limits=$?; echo "limits exit $limits"; grep -E '^  OVER|component selections' "$out/lock-limits.log"
[ "$limits" = 0 ] || { echo "STOP: a crate is over a limit, not sealed"; echo "- $(date +%H:%M) stack: release27 NOT sealed, a crate is over a source limit (🗑️generated/second-build/lock-limits.log)." >> "$ticket/coordination-1222.md"; exit 1; }
NEXT="$tree" RECORD=release27-sealed.txt LOCKS=none KEEP=0 python3 -I "$here/base27.py" || { echo "STOP: not sealed"; echo "- $(date +%H:%M) stack: sealing release27 failed (🗑️generated/second-build/seal-and-retry.out)." >> "$ticket/coordination-1222.md"; exit 1; }
sealed="$(cat "$here/release27-sealed.txt")"; echo "sealed $sealed $(date +%T)"
nohup bash "$ticket/hold-copy.sh" "$sealed" > /dev/null 2>&1 &
echo "- $(date +%H:%M) stack: release27 sealed as $sealed (held; second-build/release27-sealed.txt). Check: second-build/check.sh." >> "$ticket/coordination-1222.md"
python3 -I "$ticket/manifest-completeness.py" "$sealed" | tail -3; python3 -I "$ticket/source-completeness.py" "$sealed" 24 2>/dev/null | grep '\.rs -> '
for attempt in $(seq 1 12); do
  [ ! -e "$here/local-check-started" ] && [ "$(date +%s)" -lt "$deadline" ] || { echo "no more retries"; exit 0; }
  log="$out/check-retry-$attempt.log"; bash "$here/release27-check.sh" hub 🌎️hub semio-hub-procedural-component > "$log" 2>&1; status=$?
  echo "attempt $attempt exit $status $(date +%T): $(grep -E 'no worker could take|no ready checkout|Scheduler action preparation|could not prepare|has no registration|links are refused' "$log" | tail -1 | cut -c1-300)"
  grep -qE 'no worker could take|no ready checkout|Scheduler action preparation|could not prepare|has no registration' "$log" || { echo "TAKEN or failed otherwise: see $log"; exit 0; }
  sleep 1800
done
