#!/bin/sh
# usage: android-live.sh <debug apk>; opens our test device in a window with the app installed and keeps it open.
# Port 7820 of the device is the console of this machine, port 7823 the read-only one of fleet-live-server.sh. Ends when the window is closed.
set -eu
root=/Users/ueli/Documents/semio
sdk="$HOME/Library/Android/sdk"
adb="$sdk/platform-tools/adb"
serial=emulator-5580
export ANDROID_AVD_HOME="$root/.cache/b/t/m/native/avd"
sed -i '' 's/^hw.keyboard=.*/hw.keyboard=yes/' "$ANDROID_AVD_HOME/semio_fleet.avd/config.ini"
"$sdk/emulator/emulator" -avd semio_fleet -port 5580 -cores 4 -memory 2048 -no-audio -no-boot-anim -no-snapshot -wipe-data >/dev/null 2>&1 &
device=$!
until [ "$("$adb" -s $serial shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" = 1 ]; do
  kill -0 $device 2>/dev/null || { echo "the emulator ended before it had started"; exit 1; }
  sleep 3
done
"$adb" -s $serial install -r "$1"
"$adb" -s $serial reverse tcp:7820 tcp:7820
"$adb" -s $serial reverse tcp:7823 tcp:7823
"$adb" -s $serial shell am start -n org.semio.fleet/fleet.app.MainActivity
echo READY
wait $device || true
echo "window closed"
