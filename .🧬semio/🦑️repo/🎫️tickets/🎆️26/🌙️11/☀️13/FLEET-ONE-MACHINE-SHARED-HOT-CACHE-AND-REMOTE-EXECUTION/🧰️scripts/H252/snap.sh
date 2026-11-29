#!/bin/zsh
cd /Users/ueli/Documents/semio; G=.cache/f/graph-server
echo "waves:"; grep -a '^\[graph-wave\]' $G/read.log | python3 -c "
import sys,json
for l in sys.stdin:
  d=json.loads(l.split('] ',1)[1]);print(' ',d['done'],'/',d['total'],d['seconds'],'s parentMB',d['parentMegabytes'],'farm',d['farm'].get('workers'),d['farm'].get('adopted'))"
echo "pool snapshots (last 3 distinct):"; grep -a -o 'children busy [0-9]*, idle [0-9]*, starting [0-9]*, not started [0-9]*, queued jobs [0-9]*' $G/read.log | tail -3
echo "farm lines:"; grep -a 'farm of' $G/read.log | tail -2 | cut -c1-260
ls $G/read-stop.json 2>&1 | tail -1
