"""H146: read-only census of /Users/Shared/semio-store/v1: bytes and files per top area and sub area by age of last modification and of last access (bucket edges 1 h, 6 h, 1 d, 3 d, 7 d, 14 d, older). Nothing is changed."""
import os,sys,time,json
R="/Users/Shared/semio-store/v1";NOW=time.time()
E=[3600,6*3600,86400,3*86400,7*86400,14*86400,1e12];N=["<1h","<6h","<1d","<3d","<7d","<14d",">=14d"]
def b(age):
    for i,e in enumerate(E):
        if age<e: return i
res={}
def add(key,st):
    r=res.setdefault(key,{"files":0,"bytes":0,"mtime":[0]*7,"atime":[0]*7})
    sz=st.st_blocks*512;r["files"]+=1;r["bytes"]+=sz;r["mtime"][b(NOW-st.st_mtime)]+=sz;r["atime"][b(NOW-st.st_atime)]+=sz
def walk(path,key):
    with os.scandir(path) as it:
        for e in it:
            try:
                if e.is_dir(follow_symlinks=False): walk(e.path,key)
                elif e.is_file(follow_symlinks=False): add(key,e.stat(follow_symlinks=False))
            except OSError: pass
for top in sorted(os.listdir(R)):
    p=os.path.join(R,top)
    if not os.path.isdir(p): continue
    subs=sorted(os.listdir(p)) if top in("fleet","bootstrap","snapshots","origins") else [None]
    for s in subs:
        q=p if s is None else os.path.join(p,s)
        if os.path.isdir(q): walk(q,top if s is None else top+"/"+s)
        elif os.path.isfile(q): add(top+"/"+s,os.stat(q))
print(json.dumps({"buckets":N,"areas":res}))
