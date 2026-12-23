#!/bin/sh
# usage: overlay.sh <stage> <out>: a mirror of live by symlinks with the stage files laid over it
python3 -I - "$1" "$2" <<'P'
import os,sys,shutil
live='/Users/ueli/Documents/semio'; stage=sys.argv[1]+'/tree'; out=sys.argv[2]
shutil.rmtree(out,ignore_errors=True)
files=[os.path.relpath(os.path.join(r,f),stage) for r,_,fs in os.walk(stage) for f in fs]
real={''}
for f in files:
    d=os.path.dirname(f)
    while d: real.add(d); d=os.path.dirname(d)
for d in sorted(real,key=len):
    os.makedirs(os.path.join(out,d),exist_ok=True)
    src=os.path.join(live,d)
    if not os.path.isdir(src): continue
    for n in os.listdir(src):
        rel=os.path.join(d,n) if d else n
        if rel in real or rel in files or n in('.git','.cache'): continue
        os.symlink(os.path.join(live,rel),os.path.join(out,rel))
for f in files: shutil.copy(os.path.join(stage,f),os.path.join(out,f))
P
