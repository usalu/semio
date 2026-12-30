#!/bin/sh
# usage: android-device-run.sh [instrumentation args]; builds, boots our own fresh test device, runs every device test
# against the fixture console (SHOWCASE=1: with the showcase data; APKS and FIXTURE_TESTS override their folders) and adds the screenshots to 🗑️generated/screens. FLOOR is the free memory in percent at which the device stops (36). SKIP_BUILD=1 reuses the APKs, KEEP=1 leaves the device running.
set -eu
root=/Users/ueli/Documents/semio
ticket=$(cd "$(dirname "$0")" && pwd)
generated="$ticket/🗑️generated"
cache="$root/.cache/mobile"
sdk="$HOME/Library/Android/sdk"
adb="$sdk/platform-tools/adb"
port=5580
serial=emulator-$port
export ANDROID_AVD_HOME="$root/.cache/b/t/m/native/avd"
avd=semio_fleet
bun=$(find "$root/.cache/b/t/m/bun" -maxdepth 2 -name bun -type f | head -1)
mkdir -p "$generated"

free() { memory_pressure -Q | awk -F': ' '/free percentage/ { gsub("%", "", $2); print $2 }'; }

image=
for candidate in "$sdk"/system-images/android-*/default/arm64-v8a "$sdk"/system-images/android-*/google_apis/arm64-v8a "$sdk"/system-images/android-*/google_apis_playstore/arm64-v8a; do
  [ -f "$candidate/system.img" ] && image=${candidate#"$sdk/"} && break
done
[ -n "$image" ] || { echo "No system image. Install one in the Android SDK first."; exit 2; }

if [ ! -f "$ANDROID_AVD_HOME/$avd.ini" ]; then
  api=$(echo "$image" | cut -d/ -f2)
  tag=$(echo "$image" | cut -d/ -f3)
  play=false
  [ "$tag" != google_apis_playstore ] || play=true
  mkdir -p "$ANDROID_AVD_HOME/$avd.avd"
  printf 'avd.ini.encoding=UTF-8\npath=%s\ntarget=%s\n' "$ANDROID_AVD_HOME/$avd.avd" "$api" >"$ANDROID_AVD_HOME/$avd.ini"
  cat >"$ANDROID_AVD_HOME/$avd.avd/config.ini" <<CONFIG
AvdId=$avd
PlayStore.enabled=$play
abi.type=arm64-v8a
avd.ini.encoding=UTF-8
disk.dataPartition.size=6G
hw.cpu.arch=arm64
hw.cpu.ncore=4
hw.gpu.enabled=yes
hw.keyboard=no
hw.lcd.density=420
hw.lcd.height=2400
hw.lcd.width=1080
hw.ramSize=3072
hw.sdCard=no
image.sysdir.1=$image/
skin.name=1080x2400
skin.path=1080x2400
tag.id=$tag
vm.heapSize=256
CONFIG
fi

before=" $(pgrep -f GradleDaemon | tr '\n' ' ') "
[ "${SKIP_BUILD:-}" = 1 ] || sh "$ticket/android-build.sh" assembleDebug assembleDebugAndroidTest -q
if ! lsof "$cache/build.lock" >/dev/null 2>&1; then
  for pid in $(pgrep -f GradleDaemon || true); do
    case "$before" in *" $pid "*) ;; *) kill "$pid" || true ;; esac
  done
fi

server=
watchdog=
cleanup() {
  [ -z "$server" ] || kill "$server" 2>/dev/null || true
  [ -z "$watchdog" ] || [ "${KEEP:-}" = 1 ] || kill "$watchdog" 2>/dev/null || true
  [ "${KEEP:-}" = 1 ] || "$adb" -s $serial emu kill >/dev/null 2>&1 || true
}
trap cleanup EXIT INT TERM

"$adb" devices | grep -q "^$serial" || [ "$(free)" -ge 50 ] || { echo "Less than half of the memory is free; not starting."; exit 3; }
if ! "$adb" devices | grep -q "^$serial"; then
  "$sdk/emulator/emulator" -avd $avd -port $port -cores 4 -memory 3072 -no-window -no-audio -no-boot-anim -no-snapshot -wipe-data >"$generated/emulator.log" 2>&1 &
  echo "emulator pid $!"
fi
(while sleep 5 && pgrep -f "avd $avd -port" >/dev/null; do
  [ "$(free)" -gt "${FLOOR:-36}" ] || { echo "LOW MEMORY: stopping the emulator"; "$adb" -s $serial emu kill; }
done) >"$generated/watchdog.log" 2>&1 &
watchdog=$!
started=$(date +%s)
until [ "$("$adb" -s $serial shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" = 1 ]; do
  if [ $(($(date +%s) - started)) -ge 600 ] || ! pgrep -f "avd $avd -port" >/dev/null; then
    echo "boot timed out: $("$adb" devices)"
    tail -40 "$generated/emulator.log"
    exit 1
  fi
  sleep 5
done
echo "booted after $(($(date +%s) - started))s" | tee "$generated/boot.txt"

apks=${APKS:-$cache/android/outputs/apk}
"$adb" -s $serial install -r "$apks/debug/app-debug.apk"
"$adb" -s $serial install -r "$apks/androidTest/debug/app-debug-androidTest.apk"
"$bun" "$ticket/fixture-server.ts" >"$generated/fixture-server.log" 2>&1 &
server=$!
"$adb" -s $serial reverse tcp:7820 tcp:7820
"$adb" -s $serial shell am instrument -w -e fixture http://127.0.0.1:7820 "$@" org.semio.fleet.test/androidx.test.runner.AndroidJUnitRunner | tee "$generated/instrument.txt"
mkdir -p "$generated/screens"
"$adb" -s $serial exec-out run-as org.semio.fleet tar -C files/screens -cf - . | tar -xf - -C "$generated/screens" || echo "no screenshots"
