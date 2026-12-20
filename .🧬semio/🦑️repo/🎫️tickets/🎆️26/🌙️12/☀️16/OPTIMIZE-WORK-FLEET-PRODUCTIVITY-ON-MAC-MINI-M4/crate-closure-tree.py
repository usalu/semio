"""🌳️ Prints the mount tree of a Rust closure listing (lines, bytes, path) from measure-lib-debug.ts with subtree line sums. Usage: crate-closure-tree.py LISTING ENTRY [DEPTH]"""
import os,re,sys
root="/Users/ueli/Documents/semio"
rows={}
for l in open(sys.argv[1]):
    p=l.rstrip("\n").split(None,2)
    if len(p)==3 and p[0].isdigit(): rows[p[2]]=int(p[0])
entry=sys.argv[2];depth=int(sys.argv[3]) if len(sys.argv)>3 else 6
kids={}
for f in rows:
    t=open(f"{root}/{f}",encoding="utf8",errors="replace").read()
    kids[f]=[os.path.normpath(os.path.join(os.path.dirname(f),m)) for m in re.findall(r'#\[path\s*=\s*"([^"]+)"\]',t)]
    d=os.path.dirname(f)
    for m in re.findall(r'^\s*(?:pub(?:\([a-z]+\))?\s+)?mod\s+(\w+)\s*;',t,re.M):
        for c in (f"{d}/{m}.rs",f"{d}/{m}/mod.rs"):
            if c in rows: kids[f].append(c)
seen=set()
def total(f,s=None):
    s=s if s is not None else set()
    if f in s or f not in rows: return 0
    s.add(f);return rows[f]+sum(total(k,s) for k in kids.get(f,[]))
def show(f,d):
    if f in seen or f not in rows: return
    seen.add(f)
    print("  "*d+f"{total(f)} ({rows[f]}) {f.split('/')[-3] if f.endswith('🦀️.rs') else ''}/{f.split('/')[-2]}/{f.split('/')[-1]}  [{f}]" if d<depth else "",end="\n" if d<depth else "")
    for k in kids.get(f,[]):show(k,d+1)
show(entry,0)
