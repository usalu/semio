#!/bin/sh
# usage: android-device-final.sh <apk folder> <fixture folder> [tests|quick]; runs every device test (tests), those without the real server (quick) or the screenshot tour
# on our own test device and stops at the first failure. FLOOR is the free memory in percent at which the device stops (45).
T=$(cd "$(dirname "$0")" && pwd)
G="$T/🗑️generated"
S="$G"
mkdir -p "$G"
export APKS="$1" FIXTURE_TESTS="$2"
[ -f "$APKS/debug/app-debug.apk" ] && [ -f "$FIXTURE_TESTS/gateway.json" ] || { echo "missing APK or fixtures"; exit 2; }
unset SHOWCASE
export FLOOR="${FLOOR:-45}"
stop() { "$HOME/Library/Android/sdk/platform-tools/adb" -s emulator-5580 emu kill >/dev/null 2>&1; while pgrep -f "avd semio_fleet -port" >/dev/null; do sleep 1; done; echo "emulator stopped"; }
trap stop EXIT
run() {
  want=$1; shift
  for attempt in 1 2 3 4 5; do
    while ! pgrep -f "avd semio_fleet -port" >/dev/null && [ "$(memory_pressure -Q | awk -F': ' '/free percentage/ { gsub("%", "", $2); print $2 }')" -lt 50 ]; do sleep 20; done
    : >"$G/instrument.txt"
    SKIP_BUILD=1 KEEP=1 sh "$T/android-device-run.sh" "$@" >>"$S/device-final-detail.log" 2>&1
    grep -q '^OK (\|^Tests run:' "$G/instrument.txt" && break
    echo "interrupted: $* (attempt $attempt)"; sleep 10
  done
  cp "$G/instrument.txt" "$S/instrument-$want.txt"
  echo "== $want: $(grep '^OK (\|^Tests run:' "$G/instrument.txt")"
  grep -q '^OK (' "$G/instrument.txt" || { grep '^[0-9]*) \|Error:\|Exception:' "$G/instrument.txt" | head -20; echo "STOPPED at $want"; exit 1; }
}
: >"$S/device-final-detail.log"
date
if [ "$3" = tests ] || [ "$3" = quick ]; then
run tls -e class fleet.live.TlsTest
run suite -e notClass fleet.app.TourTest,fleet.live.TlsTest
run draft-write -e class fleet.app.StressTest#anUnsavedDraftOutlivesTheProcess -e draft write
run draft-read -e class fleet.app.StressTest#anUnsavedDraftOutlivesTheProcess -e draft read
[ "$3" = tests ] || { date; echo "QUICK TESTS DONE"; exit 0; }
python3 -I "$T/android-device-server.py" >"$S/device-server.log" 2>&1; status=$?
echo "== real server: exit $status"; grep -E '^OK|^Tests run|changing requests|server exit|Error:' "$S/device-server.log"
[ $status = 0 ] || { echo "STOPPED at real server"; exit 1; }
date; echo "TESTS DONE"; exit 0
fi
export SHOWCASE=1
for v in en-dark-portrait-1 en-light-portrait-1 de-dark-portrait-1 de-light-portrait-1 en-dark-landscape-1 en-light-landscape-1 de-dark-landscape-1 de-light-landscape-1; do run "tour-$v" -e class fleet.app.TourTest -e variants "$v"; done
for v in en-light-portrait-2 de-dark-portrait-2; do run "tour-$v" -e class fleet.app.TourTest -e variants "$v"; done
date; echo "ALL DONE"
