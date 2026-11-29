#!/bin/zsh
# 👁️ Appends one read line every 10 minutes and exits on a read event (pid change, stop record, upload line).
G=/Users/ueli/Documents/semio/.cache/f/graph-server
A=/Users/ueli/Documents/semio/.cache/f/sidecars/build-agent.log
W="$1"
pid0=$(python3 -c "import json;print(json.load(open('$G/read-record.json'))['read'])" 2>/dev/null)
up0=$(grep -a -c "upload of generation" "$A" 2>/dev/null)
ok0=$(grep -a "upload of generation" "$A" 2>/dev/null | grep -a -v -c "failed")
n=0
while true; do
  pid=$(python3 -c "import json;print(json.load(open('$G/read-record.json'))['read'])" 2>/dev/null)
  wave=$(grep -a "graph-wave" "$G/read.log" 2>/dev/null | tail -1 | python3 -c "import sys,json,re
l=sys.stdin.read()
m=re.search(r'\{.*\}',l)
d=json.loads(m.group(0)) if m else {}
print(d.get('done'),d.get('total'),d.get('seconds'),d.get('parentMegabytes'),(d.get('farm') or {}).get('workers'))" 2>/dev/null)
  busy=$(grep -a -o "children busy [0-9]*" "$G/read.log" 2>/dev/null | tail -200 | sort | uniq -c | tr '\n' ';')
  ok=$(grep -a "upload of generation" "$A" 2>/dev/null | grep -a -v -c "failed")
  if (( n % 10 == 0 )); then echo "- $(date +%H:%M) [coordinator] read=$pid wave(done total s treeMB farm)=$wave busy=[$busy]" >> "$W/read-watch.md"; fi
  [ -f "$G/read-stop.json" ] && [ "$G/read-stop.json" -nt "$G/read-record.json" ] && { echo "EVENT stop $(cat $G/read-stop.json | cut -c1-400)"; exit 0; }
  [ "$pid" != "$pid0" ] && { echo "EVENT pid $pid0 -> $pid"; tail -3 "$A" | cut -c1-300; exit 0; }
  [ "$ok" != "$ok0" ] && { echo "EVENT upload"; grep -a "upload of generation" "$A" | tail -2 | cut -c1-300; exit 0; }
  n=$((n+1)); (( n >= 120 )) && { echo "EVENT timeout 2h: $wave"; exit 0; }
  sleep 60
done
