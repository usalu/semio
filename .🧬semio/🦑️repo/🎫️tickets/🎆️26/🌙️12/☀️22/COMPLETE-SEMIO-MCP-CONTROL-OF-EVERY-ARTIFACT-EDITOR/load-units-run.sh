#!/bin/sh
# 📈️ One queue turn, refused until .cache/native-mcp/sets/1 exists (set 1 links from an unchanged copy): fold fixes and load-units law into the build copy, then both saved-pair laws; the built test program is kept in .cache/native-mcp/probe-bin/load-units.
# Queue it as: NATIVE_FIRST=1 NATIVE_NEXT=2 NATIVE_MEMORY=2600 sh "$T/native-cargo.sh" --hold sh "$T/load-units-run.sh"
cd /Users/ueli/Documents/semio || exit 1
[ -e .cache/native-mcp/sets/1 ] || { echo "set 1 is not taken yet: the copy stays unchanged" >&2; exit 75; }
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
S="$T/🗑️generated/shared"; mkdir -p "$S"
export NATIVE_FIRST=1 NATIVE_NEXT=2 NATIVE_MEMORY=2600
K="$PWD/.cache/native-mcp/load-units-backup"; rm -rf "$K"; mkdir -p "$K"
python3 "$T/load-units-run.py" --list > "$K/files" || exit 1
python3 "$T/jobs-copy-backup.py" save "$K" || exit 1
restore() { python3 "$T/jobs-copy-backup.py" restore "$K"; echo "error: $1, copy restored"; exit 1; }
python3 "$T/load-units-run.py" || restore apply
sh "$T/native-cargo.sh" test --offline -p semio-os-store-sync-tests-2 --lib --no-run > "$S/load-units-build.log" 2>&1 || restore "build red (see load-units-build.log)"
program="$(sed -n 's/.*Executable unittests .*(\(.*\))$/\1/p' "$S/load-units-build.log" | tail -1)"
mkdir -p .cache/native-mcp/probe-bin && cp "$program" .cache/native-mcp/probe-bin/load-units
.cache/native-mcp/probe-bin/load-units saved_pair --nocapture --test-threads=1 > "$S/load-units-7.log" 2>&1
