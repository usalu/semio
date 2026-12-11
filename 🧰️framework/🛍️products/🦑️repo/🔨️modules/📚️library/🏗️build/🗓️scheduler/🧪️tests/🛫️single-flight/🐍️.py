#!/usr/bin/env python3
"""🐍️ Independent oracle of the single-flight key and the in-flight-break retry rule. It shares no code with `../../../🧭️invocation/🗓️schedule/🟦️.ts`: it reads the presentation flags of the queue-view schema and the fixture next to it and prints, per request, its input fingerprint and its dedupe key, then the verdict of every retry row.
usage: 🐍️.py cargo <fixture.json>   print {world: {request id: fingerprint or "unresolved"}} of the cargo section
usage: 🐍️.py command <directory>   print the fingerprint of a working directory of an unplanned command (or `unbounded`)
usage: 🐍️.py <fixture.json>   print one JSON document {"keys": {id: key}, "fingerprints": {id: sha256}, "retries": {id: verdict}}
Python 3.9 compatible."""
import re
import hashlib,json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
POLICY=json.load(open(os.path.join(HERE,"..","..","..","📋️queue-view","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]["Policy"]["const"]

def normalize(args):
    kept=[];rest=False;at=0
    while at<len(args):
        token=args[at]
        if rest or not token.startswith("--") or token=="--":
            if token=="--": rest=True
            kept.append(token);at+=1;continue
        name=token.split("=")[0]
        if name not in POLICY["presentationFlags"]:
            kept.append(token);at+=1;continue
        if "=" not in token and name in POLICY["valueFlags"] and at+1<len(args) and not args[at+1].startswith("--"): at+=1
        at+=1
    return kept

def fingerprint(request,scope):
    rows=sorted(task for task in scope if task in request["keys"])
    text="\n".join("%s=%s"%(task,request["keys"][task]) for task in rows) if rows else "generation:"+request["generationKey"]
    return hashlib.sha256(text.encode("utf8")).hexdigest()

def key(args,print_):
    normalized=normalize(args)
    head=normalized[:normalized.index("--")] if "--" in normalized else normalized
    label=" ".join(head[:2])[:200]
    wide=next((row for row in SCHEDULER["machineWideTargets"] if normalized[1:2] in ([row],[row+":release"])),None) if normalized[:1]==["run"] else None
    if wide: label="run "+wide
    return label+"#"+hashlib.sha256(json.dumps([["run",wide]] if wide else [normalized,print_],separators=(",",":"),ensure_ascii=False).encode("utf8")).hexdigest()

def lane(args):
    normalized=normalize(args)
    wide=next((row for row in SCHEDULER["machineWideTargets"] if normalized[1:2] in ([row],[row+":release"])),None) if normalized[:1]==["run"] else None
    return SCHEDULER["serialLanePrefix"]+hashlib.sha256(json.dumps(["run",wide] if wide else normalized,separators=(",",":"),ensure_ascii=False).encode("utf8")).hexdigest()

def follow(row): return "reuse" if row["installed"] is not None and row["installed"]==row["current"] else "rerun"

def verdict(row): return "retry" if row["attempt"]<row["breakRetries"] and row["failed"]!=row["current"] else "fail"

SCHEDULER=json.load(open(os.path.join(HERE,"..","..","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]["Policy"]["const"]

def command_fingerprint(cwd):
    rows=[]
    for base,names,files in os.walk(cwd):
        names[:]=[n for n in names if n not in SCHEDULER["fingerprintSkips"] and not any(n.startswith(p) for p in SCHEDULER["fingerprintSkipPrefixes"])]
        for f in files:
            if f in SCHEDULER["fingerprintSkips"] or any(f.startswith(p) for p in SCHEDULER["fingerprintSkipPrefixes"]): continue
            path=os.path.join(base,f);st=os.lstat(path)
            rows.append("%s\0%d\0%d"%(path[len(cwd):],st.st_size,st.st_mtime_ns//1000000))
            if len(rows)>SCHEDULER["fingerprintEntries"]: return "unbounded"
    return hashlib.sha256((cwd+"\n"+"\n".join(sorted(rows))).encode("utf8")).hexdigest()

CARGO_ENV=__import__("re").compile(r"^(?:RUSTFLAGS|RUSTDOCFLAGS|CARGO_ENCODED_RUSTFLAGS|CARGO_BUILD_.*|CARGO_PROFILE_.*|CARGO_TARGET_.*|CARGO_TARGET_DIR|RUSTC_WRAPPER|RUSTUP_TOOLCHAIN)$")
def sha(b): return hashlib.sha256(b).hexdigest()
def selection(args):
    packages=[];excluded=[];workspace=False;at=0
    while at<len(args):
        token=args[at];nxt=args[at+1] if at+1<len(args) else None
        if token in("--workspace","--all"): workspace=True;at+=1;continue
        named=None
        if token.startswith("--package=") : named=token[10:];target=packages
        elif token.startswith("--exclude=") : named=token[10:];target=excluded
        elif token.startswith("-p") and len(token)>2 and not token.startswith("--"): named=token[2:];target=packages
        if named is not None: target.append(named);at+=1;continue
        if token in("-p","--package") and nxt is not None: packages.append(nxt);at+=2;continue
        if token=="--exclude" and nxt is not None: excluded.append(nxt);at+=2;continue
        at+=1
    return packages,workspace,excluded

def cargo_fingerprint(spec,world,request):
    if "--" not in request["args"]: return "unresolved"
    crates={k:{**v,"files":dict(v["files"])} for k,v in spec["crates"].items()}
    for name,files in world.get("crates",{}).items(): crates[name]["files"].update(files)
    mounts={k:{m:dict(f) for m,f in v.get("mounts",{}).items()} for k,v in spec["crates"].items()}
    for name,roots in world.get("mounts",{}).items():
        for m,f in roots.items(): mounts[name][m].update(f)
    root=dict(spec["rootFiles"]);root.update(world.get("root",{}))
    env=dict(request["environment"]);env.update(world.get("environment",{}))
    cargo=request["args"][request["args"].index("--")+1:]
    packages,workspace,excluded=selection(cargo)
    seeds=sorted(crates) if workspace else list(packages)
    if not workspace and not seeds:
        cwd=request["cwd"];owner=None
        while cwd not in("","."):
            for k,v in crates.items():
                if v["dir"]==cwd: owner=k
            if owner: break
            cwd=cwd.rsplit("/",1)[0] if "/" in cwd else ""
        if owner is None: return "unresolved"
        seeds=[owner]
    if any(s not in crates for s in seeds): return "unresolved"
    reach=set(s for s in seeds if s not in excluded);stack=list(reach)
    while stack:
        for dep in crates[stack.pop()]["deps"]:
            if dep not in reach: reach.add(dep);stack.append(dep)
    rows=[]
    for name in sorted(reach):
        h=hashlib.sha256()
        for fname in sorted(crates[name]["files"]): h.update((fname+"\0").encode()+sha(crates[name]["files"][fname].encode()).encode()+b"\n")
        for m in sorted(mounts[name]):
            for fname in sorted(mounts[name][m]): h.update((m+"/"+fname+"\0").encode()+sha(mounts[name][m][fname].encode()).encode()+b"\n")
        rows.append([name,h.hexdigest()])
    declared=env.get("SEMIO_CARGO_RUNTIME_INPUTS")
    runtime=[] if declared is None else declared.split(",")
    if len(runtime)>32 or len(runtime)!=len(set(runtime)) or any(not re.fullmatch(r"[A-Z_][A-Z0-9_]{0,127}",k) or k not in env for k in runtime):
        return "unresolved"
    stamp=sorted([k,v] for k,v in env.items() if CARGO_ENV.match(k) or k in runtime)
    root_rows=[[n,sha(root[n].encode())] for n in ["Cargo.toml","Cargo.lock","rust-toolchain","rust-toolchain.toml",".cargo/config.toml",".cargo/config"] if n in root]
    doc={"selection":{"workspace":workspace,"packages":sorted(packages),"excluded":sorted(excluded)},"command":cargo,"environment":stamp,"rootFiles":root_rows,"workspaces":[["Cargo.toml",sha(root["Cargo.toml"].encode()),sha(root["Cargo.lock"].encode())]],"crates":rows}
    return sha(json.dumps(doc,separators=(",",":"),ensure_ascii=False).encode())

if __name__=="__main__":
    if sys.argv[1]=="cargo":
        spec=json.load(open(sys.argv[2],encoding="utf8"))["cargo"]
        print(json.dumps({w:{r["id"]:cargo_fingerprint(spec,spec["worlds"][w],r) for r in spec["requests"]} for w in spec["worlds"]}));sys.exit(0)
    if sys.argv[1]=="command":
        print(command_fingerprint(sys.argv[2]));sys.exit(0)
    fixture=json.load(open(sys.argv[1],encoding="utf8"));scope=fixture["scopes"]["core:build"]
    prints={r["id"]:fingerprint(r,scope) for r in fixture["requests"]}
    print(json.dumps({"keys":{r["id"]:key(r["args"],prints[r["id"]]) for r in fixture["requests"]},"fingerprints":prints,"lanes":{r["id"]:lane(r["args"]) for r in fixture["requests"]},"retries":{r["id"]:verdict(r) for r in fixture["retries"]},"follows":{r["id"]:follow(r) for r in fixture["follows"]}},ensure_ascii=False))
