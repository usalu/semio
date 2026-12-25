import pathlib,re,os
exec(open(str(pathlib.Path(__file__).with_name('bitmap-test-only-uses.py'))).read().split('roots=[B')[0])
def modules(lib):
    """product files of one crate: follows mod declarations and #[path], skipping gated items"""
    seen=[]; todo=[(lib,True)]
    while todo:
        f,root=todo.pop()
        if not f.exists(): continue
        raw=f.read_text(); out=raw
        # drop gated items, keeping path strings
        gated=re.compile(r'#\[cfg\((?:test|any\(test,\s*feature\s*=\s*"testkit"\)|feature\s*=\s*"testkit"|all\(test[^\]]*)\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?(?:mod\s+\w+\s*(?:;|\{)|use[^;]*;|extern crate[^;]*;)')
        while True:
            m=gated.search(out)
            if not m: break
            i=m.end()
            if m[0].endswith("{"):
                d=1
                while i<len(out) and d:
                    d+={"{":1,"}":-1}.get(out[i],0); i+=1
            out=out[:m.start()]+out[i:]
        seen.append((f,out))
        base=f.parent if root or f.name in("mod.rs","🦀️.rs") else f.parent/f.stem
        stack=[]; 
        for m in re.finditer(r'#\[path\s*=\s*"([^"]*)"\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*(;|\{)|(?<![\w])mod\s+(\w+)\s*(;|\{)|(\{)|(\})',out):
            if m[6]: stack.append(None)
            elif m[7]:
                if stack: stack.pop()
            else:
                path,name,end=(m[1],m[2],m[3]) if m[2] else (None,m[4],m[5])
                prefix=base
                for s in stack:
                    if s is not None: prefix=prefix/s
                if end=="{": stack.append(path if path is not None else name)
                else:
                    cands=[prefix/path] if path else [prefix/name/"mod.rs",prefix/(name+".rs")]
                    if path and not stack: cands=[f.parent/path]
                    for c in cands:
                        c=pathlib.Path(os.path.normpath(c))
                        if c.exists(): todo.append((c,path is not None)); break
    return seen
total=0
for c in B.rglob("Cargo.toml"):
    if "target" in c.parts or any("🧪️" in x for x in c.parts): continue
    sec={}; cur=""
    for line in c.read_text().split("\n"):
        h=re.match(r'\s*\[\[?([^\]]+)\]',line)
        if h: cur=h[1]; sec.setdefault(cur,[]); continue
        sec.setdefault(cur,[]).append(line)
    if "package" not in sec: continue
    def keys(suffix):
        out=set()
        for name,lines in sec.items():
            if name==suffix or name.startswith("target.") and name.endswith("."+suffix): out|={m[1] for l in lines if (m:=re.match(r'([\w-]+)\s*[=.]',l))}
            elif name.startswith(suffix+"."): out.add(name.split(".",1)[1])
        return {d.replace("-","_") for d in out}
    dev=keys("dev-dependencies")-keys("dependencies")
    lib=None
    for k in ("lib","bin"):
        for l in sec.get(k,[]):
            m=re.match(r'path\s*=\s*"([^"]*)"',l)
            if m and not lib: lib=m[1]
    lib=lib or "src/lib.rs"
    pkg=next((m[1] for l in sec["package"] if (m:=re.match(r'name\s*=\s*"([^"]*)"',l))),"?")
    files=modules(pathlib.Path(os.path.normpath(c.parent/lib))); total+=len(files)
    for f,src in files:
        if is_test(f): continue
        o,_=raw_split(f)
        for n in dev:
            if re.search(r'(?<![\w:])(?:::)?\b'+n+r'\s*::',o) and not re.search(r'\bmod\s+'+n+r'\b|\bas\s+'+n+r'\b|use\s+(?:crate|super)::[^;]*\b'+n+r'\b',o):
                print(pkg,n,str(f.relative_to(B))[-80:])
print("checked files",total)
