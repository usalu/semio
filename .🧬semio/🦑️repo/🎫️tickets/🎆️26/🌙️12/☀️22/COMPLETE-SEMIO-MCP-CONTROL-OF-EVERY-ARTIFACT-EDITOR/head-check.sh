#!/bin/sh
# 📇️ One queue turn for the whole head-record change: the two fold fixes and the head work into the build copy, one check of
# the crates they touch (the copy is restored when it is red), then the test programs, built, kept in
# .cache/native-mcp/probe-bin and run under a time limit: the load units of every case, with head and without (forced full
# replay), and the history and store laws.
# Queue it as: NATIVE_FIRST=1 NATIVE_NEXT=3 NATIVE_MEMORY=2600 sh "$T/native-cargo.sh" --hold sh "$T/head-check.sh"
cd /Users/ueli/Documents/semio || exit 1
[ -e .cache/native-mcp/sets/1 ] || { echo "set 1 is not taken yet: the copy stays unchanged" >&2; exit 75; }
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
S="$T/🗑️generated/shared"; mkdir -p "$S"
export NATIVE_FIRST=1 NATIVE_NEXT=3 NATIVE_MEMORY=2600
K="$PWD/.cache/native-mcp/head-backup"; rm -rf "$K"; mkdir -p "$K"
{ python3 "$T/head-apply.py" --list; python3 "$T/load-units-run.py" --list; } | awk '!seen[$0]++' > "$K/files" || exit 1
python3 "$T/jobs-copy-backup.py" save "$K" || exit 1
restore() { python3 "$T/jobs-copy-backup.py" restore "$K"; echo "error: $1, copy restored"; exit 1; }
python3 "$T/load-units-run.py" || restore "fold hunks did not apply"
python3 "$T/head-apply.py" || restore "head work did not apply"
sh "$T/native-cargo.sh" check --offline --keep-going --tests -p semio-os-history -p semio-os-store-sync-tests-2 -p semio-os-store-engine -p semio-os-store-codec-factory -p semio-plugin -p semio-plugin-tests-16 -p semio-plugin-document-media > "$S/head-check.log" 2>&1 || restore "check red (see head-check.log)"
rm -rf "$K"
echo CHECK-OK
B="$PWD/.cache/native-mcp/probe-bin"; mkdir -p "$B"
sh "$T/native-cargo.sh" test --offline --no-run -p semio-os-history -p semio-os-store-sync-tests-2 --lib > "$S/head-build.log" 2>&1 || { echo "error: test programs did not build (see head-build.log)"; exit 1; }
keep() { program="$(sed -n "s/.*Executable unittests .*(\(.*\/$1-[^)]*\))$/\1/p" "$S/head-build.log" | tail -1)"; cp "$program" "$B/$2"; }
keep semio_os_store_sync_tests_2 load-units || exit 1
keep semio_os_history history-laws || echo "error: history test program not found"
limit() { perl -e 'alarm shift; exec @ARGV' "$@"; }
limit 1500 "$B/load-units" saved_pair --nocapture --test-threads=1 > "$S/load-units-7.log" 2>&1; echo "load units exit $?"
limit 600 "$B/load-units" supersede_replay_tests --test-threads=1 > "$S/head-store-laws.log" 2>&1; echo "store laws exit $?"
limit 600 "$B/history-laws" > "$S/head-history-laws.log" 2>&1; echo "history laws exit $?"
