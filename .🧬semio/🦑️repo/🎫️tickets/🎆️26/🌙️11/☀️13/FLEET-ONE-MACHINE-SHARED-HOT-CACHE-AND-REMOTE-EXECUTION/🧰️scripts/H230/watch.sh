#!/bin/zsh
setopt null_glob
cd /Users/ueli/Documents/semio
G=.cache/f/graph-server
t=$(date +%H:%M)
rec=$(python3 -c "import json;d=json.load(open('$G/read-record.json'));print(d['read'] or 0,d['status'],d['runner'])" 2>/dev/null)
rp=${rec%% *}; st=$(echo $rec | awk '{print $2}')
wave=$(grep -a '^\[graph-wave\]' $G/read.log | tail -1 | python3 -c "
import sys,json
l=sys.stdin.read().strip()
try:
 d=json.loads(l.split('] ',1)[1]);print('wave %s/%s farm=%s parentMB=%s'%(d['done'],d['total'],d['farm']['workers'],d['parentMegabytes']))
except Exception: print('wave none')")
nwave=$(grep -a -c '^\[graph-wave\]' $G/read.log)
own=$(cat .cache/b/g/m/generations/s/*.progress.json 2>/dev/null | head -c 300 | python3 -c "
import sys,json
try:
 d=json.loads(sys.stdin.read());print('phase=%s %s/%s'%(d['phase'],d['done'],d['total']))
except Exception: print('progress ?')")
fin=$(cat .cache/b/g/m/generations/s/*.progress.json 2>/dev/null | python3 -c "
import sys,json
try:
 d=json.loads(sys.stdin.read());print('finish %s/%s beats=%s'%(d['finishDone'],d['finishTotal'],d['beats']))
except Exception: print('finish ?')")
rss=$(ps -axo pid=,ppid=,rss= | awk -v p=${rp:-0} '$1==p||$2==p{s+=$3}END{printf "%.1fGB(tree)",s/1048576}')
free=$(df -k .cache/b/g/m | tail -1 | awk '{printf "%dMiB",$4/1024}')
jr=$(grep -a -i -c 'journal' $G/read.log)
echo "- $t read=$rp status=$st waves#$nwave $wave; $own; $fin; RSS $rss vs grant 3072MB; graph image free $free; journal-log-lines=$jr"
