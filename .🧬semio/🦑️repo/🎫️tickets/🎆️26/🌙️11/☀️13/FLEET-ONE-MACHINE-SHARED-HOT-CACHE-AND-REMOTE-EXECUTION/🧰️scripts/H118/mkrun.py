#!/usr/bin/env python3
"""H118: scratch run tree = live checkout links + a clone of the build library with the stage overlaid. usage: mkrun.py [--fresh]"""
import os,shutil,subprocess,sys
LIVE="/Users/ueli/Documents/semio"
SCR="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H118"
R="/private/tmp/h118r";STAGE=SCR+"/stage-H118/tree"
REL="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
def linkdir(cur,lv,keep):
    os.makedirs(cur,exist_ok=True)
    for n in os.listdir(lv):
        if n==keep or n in(".git",".cache"):continue
        if not os.path.lexists(cur+"/"+n):os.symlink(lv+"/"+n,cur+"/"+n)
if "--fresh" in sys.argv:shutil.rmtree(R,ignore_errors=True)
if not os.path.isdir(R+"/"+REL):
    cur,lv=R,LIVE;parts=REL.split("/")
    for p in parts:
        linkdir(cur,lv,p);cur+="/"+p;lv+="/"+p
    shutil.rmtree(cur,ignore_errors=True)
    subprocess.run(["cp","-cR",lv,cur],check=True)
    os.makedirs(R+"/.cache",exist_ok=True)
for dp,dn,fn in os.walk(STAGE):
    for f in fn:
        s=os.path.join(dp,f);d=R+"/"+os.path.relpath(s,STAGE)
        os.makedirs(os.path.dirname(d),exist_ok=True)
        if os.path.islink(d):os.unlink(d)
        shutil.copyfile(s,d)
print(R+"/"+REL+"/🏗️build")
