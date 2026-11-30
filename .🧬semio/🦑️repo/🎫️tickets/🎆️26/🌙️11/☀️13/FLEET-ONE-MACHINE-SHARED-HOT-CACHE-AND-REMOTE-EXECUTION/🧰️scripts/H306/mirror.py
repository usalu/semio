"""H306: builds a symlink-mirror checkout of the live tree with the staged files as real files at their real relative paths (no live file is touched), so tests resolve siblings, fixtures and policy files exactly as in a real overlay. usage: mirror.py <mirror-root> <stage-dir>"""
import os,shutil,sys,json
ROOT=os.getcwd();M=os.path.abspath(sys.argv[1]);S=os.path.abspath(sys.argv[2])
tree=os.path.join(S,"tree")
deletes=set(json.load(open(os.path.join(S,"stage.json"))).get("deletes",[]))
def populate(live,mir):
    os.makedirs(mir,exist_ok=True)
    if os.path.isdir(live):
        for n in os.listdir(live):
            p=os.path.join(mir,n)
            if not os.path.lexists(p): os.symlink(os.path.join(live,n),p)
def realdir(rel):
    cur=M;live=ROOT
    if not os.path.isdir(cur): populate(ROOT,cur)
    for part in rel.split("/"):
        cur=os.path.join(cur,part);live=os.path.join(live,part)
        if os.path.islink(cur): os.remove(cur);populate(live,cur)
        elif not os.path.isdir(cur): populate(live,cur)
    return cur
if os.path.exists(M): shutil.rmtree(M)
files=[]
for dp,_,fs in os.walk(tree):
    for f in fs: files.append(os.path.relpath(os.path.join(dp,f),tree))
for rel in sorted(files):
    d=os.path.dirname(rel);cur=realdir(d) if d else M
    dest=os.path.join(cur,os.path.basename(rel))
    if os.path.lexists(dest): os.remove(dest)
    shutil.copy(os.path.join(tree,rel),dest)
for rel in deletes:
    p=os.path.join(M,rel)
    if os.path.islink(p) or os.path.exists(p):
        realdir(os.path.dirname(rel));os.remove(p)
print(len(files),"staged files mirrored")
