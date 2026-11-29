#!/bin/zsh
setopt null_glob
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
G=.cache/f/graph-server
ST="$T/🧰️scripts/H252/offset.txt"
t=$(date +%H:%M)
rec=$(python3 -c "import json;d=json.load(open('$G/read-record.json'));print(d['read'] or 0,d['status'])" 2>/dev/null)
rp=${rec%% *}; stt=${rec#* }
python3 - "$G" "$ST" "$t" "$rp" "$stt" <<'PY'
import sys,json,re,os,glob,subprocess
G,ST,t,rp,stt=sys.argv[1:6]
log=G+'/read.log'
off=0
try: off=int(open(ST).read())
except Exception: pass
size=os.path.getsize(log)
if off>size: off=0
with open(log,'rb') as f:
    f.seek(off); chunk=f.read().decode('utf8','replace')
open(ST,'w').write(str(size))
busy={}
for m in re.finditer(r'children busy (\d+), idle',chunk): busy[m.group(1)]=busy.get(m.group(1),0)+1
tot=sum(busy.values()) or 1
bd=' '.join('b%s:%d%%'%(k,round(100*v/tot)) for k,v in sorted(busy.items())) or 'none'
full=open(log,'rb').read().decode('utf8','replace').splitlines()
waves=[l for l in full if l.startswith('[graph-wave]')]
w='wave none'
if waves:
    try:
        d=json.loads(waves[-1].split('] ',1)[1]); prev=None
        if len(waves)>1: prev=json.loads(waves[-2].split('] ',1)[1])
        add=d['done']-(prev['done'] if prev else 0)
        w='wave#%d %s/%s %ss +%d units farm=%s treeMB=%s'%(len(waves),d['done'],d['total'],d.get('seconds'),add,d['farm'].get('workers'),d['parentMegabytes'])
    except Exception as e: w='wave ?'
ph='progress ?'
for p in glob.glob('.cache/b/g/m/generations/s/*.progress.json'):
    try:
        d=json.load(open(p)); ph='phase=%s %s/%s finish %s/%s'%(d['phase'],d['done'],d['total'],d.get('finishDone'),d.get('finishTotal'))
    except Exception: pass
free=subprocess.run("df -k .cache/b/g/m | tail -1 | awk '{printf \"%d\",$4/1048576}'",shell=True,capture_output=True,text=True).stdout
print('- %s read=%s status=%s %s; %s; busy-children since last line %s; graph image free %s GiB'%(t,rp,stt,w,ph,bd,free))
PY
