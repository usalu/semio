#!/bin/sh
# usage: m11-watch.sh <out-file> <iterations>
S=/Users/Shared/semio-store/v1/origins/g1-m11
for i in $(seq 1 "$2"); do
 python3 - "$S" >>"$1" <<'P'
import json,sys,time,subprocess
d=sys.argv[1]
a=json.load(open(d+'/attest.json'))
f={x['kind']:(x['count']) for x in a['failures']}
nc=subprocess.run(['nc','-z','-G','2','192.168.178.93','22977']).returncode
import os
print(time.strftime('%T'),'wall',a['wallMs'],'hlc',a['hlc'][:13],'code',a['code'][:8],'refused',f.get('refused'),'pendingOk',a['pending'].get('ok'),'src',a.get('eventSource',{}).get('state'),'nc22977',nc,'restart.json',os.path.exists(d+'/restart.json'),'outcome',os.path.exists(d+'/supervisor-outcome.json'),'mesh.json',os.path.exists(d+'/mesh.json'))
P
 sleep 30
done
