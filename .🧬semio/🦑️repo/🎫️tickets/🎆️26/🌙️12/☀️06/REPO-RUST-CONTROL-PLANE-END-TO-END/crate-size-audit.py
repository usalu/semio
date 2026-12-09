#!/usr/bin/env python3.12
"""Audits every workspace crate against the source gate (32 files, 262144 bytes): entry closure over #[path], mod, include_str!/include_bytes!."""
import os,re,sys,tomllib
root=os.path.abspath(sys.argv[1]) if len(sys.argv)>1 else os.getcwd()
import json
MAXF,MAXB=32,262144
POLICY=json.load(open(os.path.join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json")))["storage"]["sourceBoundary"]
LIMITS={(r["packageName"],r["kind"]):(r["maxSourceFiles"],r["maxSourceBytes"]) for r in POLICY.get("unitLimits",[])}
members=tomllib.load(open(os.path.join(root,"Cargo.toml"),"rb"))["workspace"]["members"]
PATH=re.compile(r'(?<!#\[cfg\(test\)\]\n)#\[path\s*=\s*"([^"]+)"\]\s*(?:pub\s*(?:\([^)]*\)\s*)?)?mod\s+(\w+)')
INC=re.compile(r'include_(?:str|bytes)!\(\s*"([^"]+)"\s*\)')
MOD=re.compile(r'^\s*(?:pub\s*(?:\([^)]*\)\s*)?)?mod\s+(\w+)\s*;',re.M)
def closure(entry):
    seen={};stack=[entry]
    while stack:
        f=os.path.normpath(stack.pop())
        if f in seen or not os.path.isfile(f):continue
        seen[f]=os.path.getsize(f)
        s=open(f,encoding="utf8",errors="replace").read()
        d=os.path.dirname(f)
        s=re.sub(r'#\[cfg\(test\)\]\s*(?:#\[path[^\]]*\]\s*)?(?:pub\s+)?mod\s+\w+\s*(?:;|\{)','',s)
        for m in PATH.finditer(s):stack.append(os.path.join(d,m.group(1)))
        for m in INC.finditer(s):stack.append(os.path.join(d,m.group(1)))
        pathed={m.group(2) for m in PATH.finditer(s)}
        for m in MOD.finditer(s):
            if m.group(1) in pathed:continue
            base=d if os.path.basename(f) in("lib.rs","main.rs","mod.rs") else os.path.join(d,os.path.splitext(os.path.basename(f))[0])
            for c in (os.path.join(base,m.group(1)+".rs"),os.path.join(base,m.group(1),"mod.rs")):
                if os.path.isfile(c):stack.append(c);break
    return seen
rows=[]
for m in members:
    cargo=os.path.join(root,m,"Cargo.toml")
    if not os.path.isfile(cargo):continue
    t=tomllib.load(open(cargo,"rb"))
    entries=[]
    if "lib" in t and "path" in t["lib"]:entries.append(t["lib"]["path"])
    for b in t.get("bin",[]):
        if "path" in b:entries.append(b["path"])
    if not entries and os.path.isfile(os.path.join(root,m,"src","lib.rs")):entries.append("src/lib.rs")
    seen={}
    for e in entries:seen.update(closure(os.path.join(root,m,e)))
    if seen:rows.append((sum(seen.values()),len(seen),t["package"]["name"],m))
rows.sort(reverse=True)
for b,n,name,m in rows:
    lf,lb=LIMITS.get((name,"library"),(MAXF,MAXB))
    if b>lb or n>lf:print(f"OVER {n:3d}/{lf} files {b:8d}/{lb} bytes {name}")
    elif b>=lb*0.85 or n>=lf*0.9:print(f"near {n:3d}/{lf} files {b:8d}/{lb} bytes {name}")
print(len(rows),"crates audited (library closure without cfg(test) modules, against the authored unit limits)")
if len(sys.argv)>2:
    start=os.path.join(root,sys.argv[2],"Cargo.toml");deps=set();todo=[start]
    while todo:
        c=todo.pop();t=tomllib.load(open(c,"rb"))
        for sec in ("dependencies","build-dependencies"):
            for k,v in t.get(sec,{}).items():
                if isinstance(v,dict) and "path" in v:
                    n=os.path.normpath(os.path.join(os.path.dirname(c),v["path"],"Cargo.toml"))
                    if n not in deps:deps.add(n);todo.append(n)
    names={tomllib.load(open(d,"rb"))["package"]["name"] for d in deps}
    print("in the closure of",sys.argv[2]+":",*[r[2] for r in rows if r[2] in names and (r[0]>LIMITS.get((r[2],"library"),(MAXF,MAXB))[1] or r[1]>LIMITS.get((r[2],"library"),(MAXF,MAXB))[0])])
