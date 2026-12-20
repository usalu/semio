"""🔗️ For each direct mount of the repo-cli root module lists its lines and the `crate::` paths its subtree uses outside itself. Usage: crate-closure-deps.py LISTING"""
import os,re,sys,collections
root="/Users/ueli/Documents/semio"
rows={}
for l in open(sys.argv[1]):
    p=l.rstrip("\n").split(None,2)
    if len(p)==3 and p[0].isdigit(): rows[p[2]]=int(p[0])
def kids(f):
    t=open(f"{root}/{f}",encoding="utf8",errors="replace").read();d=os.path.dirname(f);o=[os.path.normpath(os.path.join(d,m)) for m in re.findall(r'#\[path\s*=\s*"([^"]+)"\]',t)]
    for m in re.findall(r'^\s*(?:pub(?:\([a-z]+\))?\s+)?mod\s+(\w+)\s*;',t,re.M):
        for c in (f"{d}/{m}.rs",f"{d}/{m}/mod.rs"):
            if c in rows:o.append(c)
    return [k for k in o if k in rows]
def sub(f,s=None):
    s=s if s is not None else set()
    if f in s:return s
    s.add(f)
    for k in kids(f):sub(k,s)
    return s
top="🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🦀️.rs"
for k in kids(top):
    s=sub(k);lines=sum(rows[x] for x in s);refs=collections.Counter()
    for x in s:
        for m in re.findall(r'crate::(?:repo_cli::)?(\w+)',open(f"{root}/{x}",encoding="utf8",errors="replace").read()):refs[m]+=1
    print(lines,k.split("/")[-2],dict(refs.most_common(8)))
