#!/bin/sh
# 📈 Records the footprint of the live slice worker every 10 s (time, pid, uptime, footprint, rss) until it ends.
f=/Users/ueli/Documents/semio/.cache/f/slice-memory.json
while :; do python3 - "$f" >> "$1" <<'PY'
import json,sys,time
try:
    d=json.load(open(sys.argv[1]));print(time.strftime("%H:%M:%S"),d["pid"],d["uptimeSeconds"],d["footprintMegabytes"],d["memory"]["rss"],d["memory"]["heapUsed"],d["heap"]["objectCount"])
except Exception as e: print("err",e)
PY
sleep 10;done
