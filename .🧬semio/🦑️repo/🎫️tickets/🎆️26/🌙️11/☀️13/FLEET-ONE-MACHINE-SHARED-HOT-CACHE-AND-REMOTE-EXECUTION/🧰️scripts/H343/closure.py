import os,re,shutil,sys
live="/Users/ueli/Documents/semio"
stage=sys.argv[1]; out=sys.argv[2]; roots=sys.argv[3:]
rx=re.compile(r'''(?:from\s*|import\s*\(?\s*|import\s+)["'](\.{1,2}/[^"']+)["']''')
seen=set(); todo=[]
def src(rel):
    for base in (stage,live):
        p=os.path.join(base,rel)
        if os.path.isfile(p): return p
for r in roots: todo.append(r)
while todo:
    rel=todo.pop()
    if rel in seen: continue
    seen.add(rel)
    p=src(rel)
    if p is None: print("missing",rel); continue
    dst=os.path.join(out,rel); os.makedirs(os.path.dirname(dst),exist_ok=True); shutil.copyfile(p,dst)
    if rel.endswith(".ts") or rel.endswith(".json") and False:
        for m in rx.findall(open(p,encoding='utf8').read()):
            t=os.path.normpath(os.path.join(os.path.dirname(rel),m))
            todo.append(t)
    elif rel.endswith(".json"): pass
print(len(seen),"files")
