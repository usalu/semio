"""names that TypeScript files reachable from the given entries import (static, dynamic with destructuring) but the target file does not export"""
import os,re,sys
root=sys.argv[1]; os.chdir(root); todo=list(sys.argv[2:]); seen=set(); bad=[]
strip=lambda s:re.sub(r"/\*.*?\*/|(?<![:\"'`\\])//[^\n]*","",s,flags=re.S)
cache={}
def exports(f,trail=()):
    if f in cache: return cache[f]
    if f in trail or not os.path.exists(f): return {"*"}
    s=strip(open(f,encoding="utf8").read()); e=set(re.findall(r"export\s+(?:default\s+)?(?:declare\s+)?(?:abstract\s+)?(?:async\s+)?(?:function\*?|const|let|var|class|interface|type|enum|namespace)\s+(\w+)",s))
    for m in re.finditer(r"export\s+(?:const|let)\s*[\{\[]([^}\]]*)[\}\]]",s): e|=set(re.findall(r"\w+",m.group(1)))
    for m in re.finditer(r"export\s+(?:const|let)\s+([^;]*?);",s,re.S): e|=set(re.findall(r"(?:^|,)\s*(\w+)\s*(?::[^=,]*)?=(?!>)",m.group(1)))
    for m in re.finditer(r"export\s*(?:type\s*)?\{([^}]*)\}",s): e|={x.strip().split(" as ")[-1].strip().removeprefix("type ").strip() for x in m.group(1).split(",") if x.strip()}
    for m in re.finditer(r"export\s*\*\s*from\s*[\"']([^\"']+)[\"']",s):
        t=target(f,m.group(1)); e|=exports(t,trail+(f,)) if t else {"*"}
    if re.search(r"export\s*\*\s*as\s+(\w+)",s): e|=set(re.findall(r"export\s*\*\s*as\s+(\w+)",s))
    if "export default" in s: e.add("default")
    cache[f]=e; return e
import json
packages={}
for base,ds,fs in os.walk("."):
    ds[:]=[d for d in ds if d not in("node_modules","target",".git",".cache",".🧬semio","🗑️generated")]
    if "package.json" in fs:
        try: j=json.load(open(os.path.join(base,"package.json"),encoding="utf8"))
        except Exception: continue
        if j.get("name"): packages[j["name"]]=(os.path.normpath(base),j)
def pick(x):
    while isinstance(x,dict): x=next((x[k] for k in ("types","source","bun","import","browser","module","default") if k in x),None)
    return x if isinstance(x,str) else None
def alias(spec):
    n=next((n for n in sorted(packages,key=len,reverse=True) if spec==n or spec.startswith(n+"/")),None)
    if not n: return None
    d,j=packages[n]; sub="."+spec[len(n):]; e=j.get("exports"); r=None
    if isinstance(e,dict): r=pick(e.get(sub)) if sub in e else (pick(e) if sub=="." and not any(k.startswith(".") for k in e) else None)
    elif sub==".": r=pick(e) or j.get("types") or j.get("module") or j.get("main")
    if r is None and isinstance(e,dict):
        for k,v in e.items():
            if "*" in k:
                x,y=k.split("*",1)
                if sub.startswith(x) and sub.endswith(y): r=(pick(v) or "").replace("*",sub[len(x):len(sub)-len(y) or None]); break
    return os.path.normpath(os.path.join(d,r)) if r and r.endswith((".ts",".tsx")) and not r.endswith(".d.ts") else None
def target(f,spec):
    if not spec.startswith("."): return alias(spec)
    p=os.path.normpath(os.path.join(os.path.dirname(f),spec))
    return p if p.endswith((".ts",".tsx")) else None
while todo:
    f=todo.pop()
    if f in seen: continue
    seen.add(f)
    if not os.path.exists(f): continue
    s=strip(open(f,encoding="utf8").read())
    for names,spec in [(m.group(1),m.group(2)) for m in re.finditer(r"import\s*(?:type\s*)?(?:\w+\s*,\s*)?\{([^}]*)\}\s*from\s*[\"']([^\"']+)[\"']",s)]+[(m.group(1),m.group(2)) for m in re.finditer(r"\{([^{}]*)\}\s*(?::[^=]*)?=\s*await\s+import\(\s*[\"']([^\"']+)[\"']\s*\)",s)]:
        t=target(f,spec)
        if not t: continue
        if not os.path.exists(t): bad.append(("absent file",f,t)); continue
        e=exports(t)
        for n in names.split(","):
            n=re.split(r"\s+as\s+|:|=",n.strip().removeprefix("type "))[0].strip()
            if n and n not in e and "*" not in e: bad.append((n,f,t))
        todo.append(t)
    for m in re.finditer(r"export\s*\{([^}]*)\}\s*from\s*[\"']([^\"']+)[\"']",s):
        t=target(f,m.group(2))
        if not t: continue
        if not os.path.exists(t): bad.append(("absent file",f,t)); continue
        e=exports(t)
        for n in m.group(1).split(","):
            n=n.strip()
            if n.startswith("type "): continue
            n=n.split(" as ")[0].strip()
            if n and n not in e and "*" not in e: bad.append(("re-export "+n,f,t))
        todo.append(t)
    for spec in re.findall(r"(?:from|import)\s*\(?\s*[\"']([^\"']+)[\"']",s):
        t=target(f,spec)
        if t:
            if not os.path.exists(t): bad.append(("absent file",f,t))
            todo.append(t)
print(len(seen),"files,",len(set(bad)),"findings"); [print(n,"|",f[-90:],"|",t[-90:]) for n,f,t in sorted(set(bad))[:60]]
