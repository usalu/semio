"""Copies the tree/ files of a stage into the overlay `~/.l-H403/o/3f08/TG2` (real copies, files unlinked first, never a hard link). usage: apply.py STAGE_DIR"""
import os,shutil,sys
OV=os.path.expanduser("~/.l-H403/o/3f08/TG2")
stage=sys.argv[1];tree=os.path.join(stage,"tree")
n=0
for dp,dn,fn in os.walk(tree):
    for f in fn:
        src=os.path.join(dp,f);rel=os.path.relpath(src,tree);dst=os.path.join(OV,rel)
        d=os.path.realpath(os.path.dirname(dst))
        assert d.startswith(os.path.realpath(OV)+os.sep),dst
        os.makedirs(os.path.dirname(dst),exist_ok=True)
        if os.path.lexists(dst):os.unlink(dst)
        shutil.copyfile(src,dst);n+=1
print("applied",n,"files from",stage)
