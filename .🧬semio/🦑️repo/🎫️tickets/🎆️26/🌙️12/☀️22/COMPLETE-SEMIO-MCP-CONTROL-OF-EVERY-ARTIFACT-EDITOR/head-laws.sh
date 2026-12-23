#!/bin/sh
# 📇️ The laws and measurements of the head record, to run inside the integration turn after its check is green, on the
# copy as it then is. Logs go to 🗑️generated/shared/head-*.log and load-units-7.log; exit 1 when a law is red.
# Run it as: sh "$T/head-laws.sh"   (inside a held build turn)
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
S="$T/🗑️generated/shared"; mkdir -p "$S"
B="$PWD/.cache/native-mcp/probe-bin"; mkdir -p "$B"
export NATIVE_FIRST=1 NATIVE_MEMORY="${NATIVE_MEMORY:-2600}"
sh "$T/native-cargo.sh" test --offline --no-run -p semio-os-history -p semio-os-store-sync-tests-2 -p semio-plugin-document-media --lib > "$S/head-build.log" 2>&1 || { echo "error: head test programs did not build (head-build.log)"; exit 1; }
keep() { program="$(sed -n "s/.*Executable unittests .*(\(.*\/$1-[^)]*\))$/\1/p" "$S/head-build.log" | tail -1)"; [ -n "$program" ] && cp "$program" "$B/$2"; }
keep semio_os_store_sync_tests_2 load-units || { echo "error: store test program not found"; exit 1; }
keep semio_os_history history-laws || echo "error: history test program not found"
keep semio_plugin_document_media media-laws || echo "error: document media test program not found"
limit() { perl -e 'alarm shift; exec @ARGV' "$@"; }
red=0
limit 1500 "$B/load-units" saved_pair --nocapture --test-threads=1 > "$S/load-units-7.log" 2>&1 || red=1; echo "load units (with and without head) $?"
limit 600 "$B/load-units" supersede_replay_tests --nocapture --test-threads=1 > "$S/head-store-laws.log" 2>&1 || red=1
limit 600 "$B/history-laws" > "$S/head-history-laws.log" 2>&1 || red=1
limit 300 "$B/media-laws" a_load_that_only_burns_fuel_faults > "$S/head-idle-law.log" 2>&1 || red=1
sh "$T/native-cargo.sh" test --offline -p semio-plugin-tests-16 a_saved_pair_loads_by_its_head -- --nocapture > "$S/head-load-law.log" 2>&1 || red=1
grep -h "snapshot of\|^load of\|edits [0-9]*:\|test result\|panicked" "$S/load-units-7.log" "$S/head-store-laws.log" "$S/head-load-law.log" | cut -c1-200
[ "$red" = 0 ] && echo HEAD-LAWS-GREEN || echo "HEAD-LAWS-RED (see head-*.log)"
exit $red
