#!/usr/bin/env bash
# 🚦️ Waits until the raster run `tests-2` has been admitted (its cargo process exists), then builds the two store test crates.
cd "$(dirname "$0")/../../../../../../.." || exit 2
ticket=$(cd "$(dirname "$0")" && pwd)
admitted() {
  ps -axo pid=,ppid=,command= | python3 -c '
import sys
rows=[l.split(None,2) for l in sys.stdin if len(l.split(None,2))==3]
roots={p for p,_,c in rows if "check-raster-crates.sh test tests-2" in c}
found=set(roots)
for _ in range(12):
    found|={p for p,pp,_ in rows if pp in found}
sys.exit(0 if any(p in found and "/bin/cargo test" in c for p,_,c in rows) else 1)'
}
until admitted; do sleep 30; done
echo "tests-2 is running; queueing"
"$ticket/check-raster-crates.sh" test store-replay semio-os-store-sync-tests-1 semio-os-store-sync-tests-2 -- --nocapture
