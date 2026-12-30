#!/bin/sh
# usage: android-device-repeat.sh <apk folder> <fixture folder> <times> <test class or method>; repeats one device test and shows
# what was on screen and what the fixture console was asked when it fails. Waits until no Rust compiler runs and memory is free.
T=$(cd "$(dirname "$0")" && pwd)
G="$T/🗑️generated"
mkdir -p "$G"
export APKS="$1" FIXTURE_TESTS="$2" FLOOR="${FLOOR:-34}" SKIP_BUILD=1 KEEP=1
times=$3 test=$4 passed=0 failed=0
free() { memory_pressure -Q | awk -F': ' '/free percentage/ { gsub("%", "", $2); print $2 }'; }
trap '"$HOME/Library/Android/sdk/platform-tools/adb" -s emulator-5580 emu kill >/dev/null 2>&1; while pgrep -f "avd semio_fleet -port" >/dev/null; do sleep 1; done' EXIT
while [ $((passed + failed)) -lt "$times" ]; do
  while ! pgrep -f "avd semio_fleet -port" >/dev/null && { [ "$(free)" -lt 58 ] || pgrep -x rustc >/dev/null; }; do sleep 10; done
  sh "$T/android-device-run.sh" -e class "$test" >"$G/repeat.txt" 2>&1
  if grep -q '^OK (' "$G/repeat.txt"; then passed=$((passed + 1))
  elif grep -q '^Tests run:' "$G/repeat.txt"; then
    failed=$((failed + 1))
    grep -m1 -A4 "^java.lang.AssertionError" "$G/repeat.txt" | grep -v "^	at" | cut -c1-3000
    cat "$G/fixture-server.log"
  else echo "interrupted"; fi
done
echo "passed $passed, failed $failed"
