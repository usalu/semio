# Runs the window-load law in store-b: sh run.sh <name>
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
NATIVE_NEXT=0 sh "$T/store-b-check.sh" "$1" -p semio-os-store-sync-tests-2 --lib -- window_load_laws --nocapture
