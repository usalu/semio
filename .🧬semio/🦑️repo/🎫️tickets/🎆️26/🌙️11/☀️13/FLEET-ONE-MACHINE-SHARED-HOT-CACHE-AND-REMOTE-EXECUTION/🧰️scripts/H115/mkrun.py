import os,shutil,sys
S=os.path.dirname(os.path.abspath(__file__));LIVE="/Users/ueli/Documents/semio";R=S+"/run"
STB=open(S+"/STB.txt").read().strip();REL=os.path.relpath(STB,S+"/stage-H115/tree")
if not os.path.isdir(R):
    cur=R;lv=LIVE;os.makedirs(R)
    os.symlink(LIVE+"/node_modules",R+"/node_modules")
    for part in REL.split("/"):
        nxt=part
        for n in os.listdir(lv):
            if n!=nxt and not os.path.exists(cur+"/"+n):os.symlink(lv+"/"+n,cur+"/"+n)
        os.makedirs(cur+"/"+nxt,exist_ok=True);cur+="/"+nxt;lv+="/"+nxt
        if part==REL.split("/")[0]:pass
    for n in os.listdir(lv):
        if not os.path.exists(cur+"/"+n):os.symlink(lv+"/"+n,cur+"/"+n)
    # root files/dirs of the checkout needed by tests (tsconfig etc.)
    for n in os.listdir(LIVE):
        if n not in(".git",".cache","node_modules") and not os.path.exists(R+"/"+n):os.symlink(LIVE+"/"+n,R+"/"+n)
RB=R+"/"+REL
for new in ("🩺️watchdog","🏡️resident/🏠️machine-daemon"):
    src=STB+"/"+new;dst=RB+"/"+new
    if "/" in new:
        # resident exists live as symlink; materialize a real dir mirroring it
        top=RB+"/"+new.split("/")[0]
        if os.path.islink(top):
            tgt=os.readlink(top);os.unlink(top);os.makedirs(top)
            for n in os.listdir(tgt):os.symlink(tgt+"/"+n,top+"/"+n)
    if os.path.isdir(src):
        shutil.rmtree(dst,ignore_errors=True);shutil.copytree(src,dst)
print(RB)
