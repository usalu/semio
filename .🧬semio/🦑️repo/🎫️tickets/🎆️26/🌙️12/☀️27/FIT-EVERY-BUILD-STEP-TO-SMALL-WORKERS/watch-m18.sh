#!/bin/zsh
# 👀️ One line every 5 minutes on g1-m18 for an hour: free disk, load, stopped processes, readiness, the last error; reads only.
cd /Users/ueli/Documents/semio; o=$(mktemp)
for i in {1..12}; do
 timeout 60 repo fleet mesh call g1-m18 status --language=en > $o 2>/dev/null
 python3 -I - $o <<'P'
import json,sys
try:
    t=open(sys.argv[1]).read();r=json.JSONDecoder().raw_decode(t[t.index("{\n"):])[0]["result"]
    print("free %.2f GiB, load %s, stopped %d, zombies %s, rust mount %s"%(r["diskFreeBytes"]/2**30,r["load"],len(r["stopped"]),r["zombies"] if not isinstance(r["zombies"],list) else len(r["zombies"]),any("/semio/.cache/b/r" in m["path"] for m in r["mounts"])),end="; ")
except Exception as e: print("NO ANSWER",e,end="; ")
P
 repo fleet status --language=en 2>/dev/null | grep -E "^  g1-m18" | cut -c1-420 | sed "s/^ */$(date +%H:%M) /"
 sleep 270
done
