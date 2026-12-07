#!/bin/sh
H=$(cd "$(dirname "$0")" && pwd)
python3 - "$H" <<'PY'
import hashlib,json,os,shutil,sys
h=sys.argv[1];w=h+"/work";shutil.rmtree(w,ignore_errors=True)
sha=lambda b:hashlib.sha256(b).hexdigest()
L0,L1,L2=b"a\nb\nc\n",b"a\nB\nc\n",b"a\nBB\nc\n"
os.makedirs(w+"/live");open(w+"/live/f.txt","wb").write(L0)
def stage(name,base,tree,after):
    d=w+"/"+name;os.makedirs(d+"/tree");os.makedirs(d+"/base")
    open(d+"/tree/f.txt","wb").write(tree);open(d+"/base/"+sha(base),"wb").write(base)
    json.dump({"version":1,"id":name,"lane":name,"title":name,"bases":{"f.txt":sha(base)},"deletes":[],"after":after},open(d+"/stage.json","w"))
stage("Y",L0,L1,[]);stage("X",L1,L2,["Y"])
open(w+"/queue.txt","w").write("X %s/X Y\nY %s/Y\n"%(w,w))
PY
PRECHECK_ROOT="$H/work/live/" PRECHECK_TTL=0 python3 "$H/../conflicts.py" "$H/work/queue.txt" 10 > "$H/work/actual.txt" 2>/dev/null
printf 'X OK\nY OK\n' > "$H/work/expected.txt"
if diff "$H/work/expected.txt" "$H/work/actual.txt"; then echo PASS; rm -rf "$H/work"; else echo FAIL; exit 1; fi
