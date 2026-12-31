#!/bin/sh
# 💽️ Free disk and memory of g1-m17 by its own records; exit 1 below 29 GiB (word of remote-exec, 31 December) or with a record older than 10 minutes. Usage: sh disk-of-m17.sh
python3 -I - <<'P'
import json,sys,time
B="/Users/Shared/semio-store/v1/origins/g1-m17/";h=json.load(open(B+"host.json"));m=json.load(open(B+"memory.json"));d=h["disk"]["freeBytes"]/2**30;age=time.time()-h["atMs"]/1000
print(time.strftime("%T"),f"g1-m17 free disk {d:.1f} GiB ({age:.0f} s old), available {m['host']['availableMegabytes']} MB, {m['level']}");sys.exit(d<29 or age>600)
P
