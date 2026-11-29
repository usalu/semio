"""usage: bypass.py <merged-tree> <also.txt>: prints the live files that a member of the overlay reaches and that themselves reach a member: left out of the overlay they route the import chain back to the live copy of a staged file"""
import os,re,sys
ROOT="/Users/ueli/Documents/semio/";tree,also=sys.argv[1:3]
spec=re.compile(r'''(?:from|import|require)\s*\(?\s*["'](\.{1,2}/[^"']+)["']''')
members=set()
for d,_,fs in os.walk(tree):
    for f in fs: members.add(os.path.relpath(os.path.join(d,f),tree))
members|={l.strip() for l in open(also,encoding="utf-8") if l.strip()}
def src(rel): return (tree+"/"+rel) if os.path.exists(tree+"/"+rel) else ROOT+rel
def deps(rel):
    if not rel.endswith((".ts",".mts",".tsx")): return []
    try: t=open(src(rel),encoding="utf-8").read()
    except Exception: return []
    out=[]
    for s in spec.findall(t):
        p=os.path.normpath(os.path.join(os.path.dirname(rel),s))
        if os.path.exists(src(p)) and os.path.isfile(src(p)): out.append(p)
    return out
reach={};seen=set();stack=[m for m in members];live=set()
while stack:
    r=stack.pop()
    if r in seen: continue
    seen.add(r)
    for d in deps(r):
        if d not in members: live.add(d)
        stack.append(d)
memo={}
def hits(r,path=()):
    if r in members: return True
    if r in memo: return memo[r]
    if r in path: return False
    v=any(hits(d,path+(r,)) for d in deps(r));memo[r]=v;return v
for r in sorted(live):
    if hits(r): print(r)
