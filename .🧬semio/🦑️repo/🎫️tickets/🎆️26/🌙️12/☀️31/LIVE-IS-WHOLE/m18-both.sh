#!/bin/sh
# 🐎️ Renderer, then the hub apps on g1-m18, the second only when remote-exec's conditions of 31 December hold: 24 GiB free, the renderer ended by itself (Cargo's own end, not a limit), the compiler pool's line stands in its cargo.log. Usage: sh m18-both.sh
cd "$(dirname "$0")" || exit 9; H="$HOME/.local/share/semio"; W="🗑️generated/m18-whole-12-renderer-lib-watch.log"; C="$H/whole-12-renderer-out/cargo.log"; rm -f "$C"
rm -f "$W"; sh on-m18.sh renderer 7200; r=$?
[ -f "$C" ] || { echo "STOP: no cargo.log came back"; exit 4; }
grep -q '"build-finished"' "$C" || { echo "STOP: Cargo did not reach its end"; exit 4; }
grep -qE 'LIMIT|cancel' "$W" && { echo "STOP: ended by a limit"; tail -3 "$W" | cut -c1-300; exit 4; }
grep -hE "memory broker budget|Speicherbudget des Brokers" "$C" "🗑️generated/m18-whole-12-renderer-lib.log" | head -3 | cut -c1-300 | grep . || { echo "STOP: the line of the compiler pool is missing, the cache was off"; exit 4; }
python3 -I -c 'import json,sys;f=json.load(open("/Users/Shared/semio-store/v1/origins/g1-m18/host.json"))["disk"]["freeBytes"]/2**30;print("free disk %.1f GiB"%f);sys.exit(f<24)' || { echo "STOP: less than 24 GiB free on g1-m18"; exit 4; }
sh on-m18.sh apps 7200; exit $?
