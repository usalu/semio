#!/bin/sh
# 📈 Samples the live slice worker memory file every 15 s into one line each (pid, uptime, rss, heapUsed, external, objects, phase) until the pid ends.
f=/Users/ueli/Documents/semio/.cache/f/slice-memory.json; out=$1
while :; do
  python3 - "$f" >> "$out" <<'PY'
import json,sys,time
try:
    d=json.load(open(sys.argv[1]));m=d["memory"]
    print(json.dumps({"t":time.strftime("%H:%M:%S"),"pid":d["pid"],"up":d["uptimeSeconds"],"rss":m["rss"],"heapUsed":m["heapUsed"],"external":m["external"],"objs":d["heap"]["objectCount"],"phase":d["phase"]["name"],"done":d["phase"]["done"],"total":d["phase"]["total"]}))
except Exception as e: print("err",e)
PY
  sleep 15
done
