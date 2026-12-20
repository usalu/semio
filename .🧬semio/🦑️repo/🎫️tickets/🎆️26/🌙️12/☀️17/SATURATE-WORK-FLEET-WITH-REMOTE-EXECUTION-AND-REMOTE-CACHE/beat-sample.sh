#!/bin/sh
# usage: beat-sample.sh <worker>... ; prints one line per worker: load, beat step, lag, turns, checkpoint age
T="$(dirname "$0")"
for w in "$@"; do
 ( "$T/rr.sh" fleet mesh call "$w" status --json 2>/dev/null | python3 -c "
import sys,json
t=sys.stdin.read()
try:
 d=json.loads(t[t.find('{'):]); r=d['result']; f=r['boot']['facts']; b=f['beat']
 print('$w','load',r['load'],'step',b['step'],'lag',b['lagMs'],'turns',b['turns'],'ckptAge',f['checkpoint']['ageMs'] if f.get('checkpoint') else None,'disk',round(r['diskFreeBytes']/2**30))
except Exception as e: print('$w','ERR',t[:100].replace(chr(10),' '))
" ) &
done
wait
