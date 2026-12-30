#!/bin/zsh
# 🫀️ Start time of the native sync daemon on the seven delicate machines (or the given ones); reads only. Run before a landing and ten minutes after; compare the lines.
cd /Users/ueli/Documents/semio; d=$(mktemp -d); m=(${@:-g1-m02 g1-m06 g1-m08 g1-m11 g1-m17 g1-m20 g1-m22}); m=(${=m})
for x in $m; do (timeout 75 repo fleet mesh call $x status --language=en > $d/$x 2>&1) & done; wait
for x in $m; do python3 -I - $d/$x $x <<'P'
import json,sys,time
try:
    t=open(sys.argv[1]).read();r=json.JSONDecoder().raw_decode(t[t.index("{\n"):])[0]["result"];b=r["boot"]["daemon"]
    print(sys.argv[2],"native" if b["native"] else "NOT NATIVE","alive" if b["alive"] else "NOT ALIVE","pid",b["pid"],"since",time.strftime("%d %b %H:%M",time.localtime((r["wallMs"]-b["ageMs"])/1000)))
except Exception as e: print(sys.argv[2],"NO ANSWER",repr(e)[:80])
P
done
