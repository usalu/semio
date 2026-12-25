#!/bin/sh
# 🔂️ One full round after a source change: compile the component on pinned inputs, bring the newer data files back, build the browser engines if they are missing, bundle and run all journeys on the bundle; publishes nothing. Usage (repo root): sh <this file> <pinned component run>
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"; copy="$HOME/.rb/shooting"; L="$G/site-component-release.log"
[ -d "$copy-newer" ] || python3 -I "$T/site-pin.py" "$copy" pin "$1" | tail -1
: > "$L"
sh "$T/when-memory.sh" site-component.sh release
if ! grep -qa "component build exit 0" "$L"; then
  grep -aE ": error(\[E|: )" "$L" | grep -v xcrun | sed -E 's/^\[[^]]*\] [^ ]+ //' | sort | uniq -c | head -12 | cut -c1-300
  grep -aE -A1 ": error\[" "$L" | grep -aoE "([^/]+/){3}[^/]+\.rs:[0-9]+:[0-9]+" | sort -u | head -20
  exit 1
fi
echo "component $(date +%T)"
python3 -I "$T/site-pin.py" "$copy" unpin "$1"
if [ ! -d .cache/b/p/m/browser/release/wasm-packages ]; then SHOOTING_ENGINE_VARIANT=note sh "$T/site-engines.sh" release || exit 3; fi
python3 -I "$T/site-settle.py" "$copy" || exit 2
for n in 1 2 3 4 5 6 7 8 9 10; do sh "$T/site-journey.sh" "$G/site" $n 2>&1 | grep -E "PASS|FAIL" | cut -c1-900; done
