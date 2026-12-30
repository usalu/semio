#!/bin/sh
# ⚖️ compare-with-live.sh <control stage> <stage> <out folder> <test file>...: each file bounded with live's text and with the stage's, one after the other, and one line per file with the names that differ.
T="$HOME/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; c="$1"; s="$2"; o="$3"; shift 3; mkdir -p "$o"; n=0
for f in "$@"; do n=$((n+1)); for v in live stage; do [ $v = live ] && g="$c" || g="$s"; "$T/bounded-stage-test.sh" "$g" "$f" > "$o/$n-$v.log" 2>&1; done
python3 -I - "$o/$n-live.log" "$o/$n-stage.log" "$f" <<'P'
import re,sys
r=lambda p:(set(re.sub(r" \[[\d.]+ms\]$","",m) for m in re.findall(r"^\(fail\) (.*)$",open(p,errors="replace").read(),re.M)),(re.findall(r"^ *(\d+) pass$",open(p,errors="replace").read(),re.M) or ["?"])[-1])
(a,x),(b,y)=r(sys.argv[1]),r(sys.argv[2]);print(sys.argv[3].split("📚️library/")[-1][-90:],"| live",x,"pass",len(a),"fail | stage",y,"pass",len(b),"fail | only stage:",sorted(z[:110] for z in b-a) or "-","| only live:",sorted(z[:110] for z in a-b) or "-",flush=True)
P
done
