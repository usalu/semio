"""Builds `b7-2-live-check-stage`: round-record-5a8 and b7-2 over the present live tree (5a8 is live). Files changed on both sides are merged three-way; the four without a clean text merge are resolved below: two by exact text, the two compact catalogues by projecting the merged authored catalogue. Any other conflict ends the run. Rebuilt from scratch each time; never edits another stage."""
import hashlib,json,os,shutil,subprocess,tempfile
S=os.path.expanduser("~/.local/share/semio/");root="/Users/ueli/Documents/semio/";target=S+"b7-2-live-check-stage"
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";O=B+"⚙️operations/"
catalogue,runtime,help_=O+"🔣️catalog.json",O+"🗜️runtime/🔣️.json",O+"📖️help/🗜️runtime/🔣️.json"
host,mounts=B+"🏡️resident/🏛️service/🌐️host/🟨️.mjs",B+"🚧️limits/🧭️module-paths/🟦️.ts"
fields=["name","synopsis","flags","examples","summary","subcommands","notes"]
def read(path): return open(path,"rb").read() if os.path.isfile(path) else None
def digest(data): return None if data is None else hashlib.sha256(data).hexdigest()
def compact(value): return (json.dumps(value,ensure_ascii=False,separators=(",",":"))+"\n").encode()
def projections(data):
    whole=json.loads(data)
    return compact(whole),compact({**whole,"operations":[{field:one[field] for field in fields if field in one} for one in whole["operations"]]})
def merge(ours,base,theirs):
    with tempfile.TemporaryDirectory() as folder:
        names=[os.path.join(folder,name) for name in ("ours","base","theirs")]
        for name,data in zip(names,(ours,base,theirs)): open(name,"wb").write(data)
        run=subprocess.run(["git","merge-file","-p",*names],capture_output=True)
    return run.stdout if run.returncode==0 else None
def replaced(data,old,new):
    text=data.decode()
    if text.count(old)!=1: raise SystemExit("resolution text occurs %d times: %s"%(text.count(old),old[:90]))
    return text.replace(old,new).encode()
def resolve(path,ours,base,theirs):
    if path==host:
        identify="identify:ports.reload.identify,replace"
        changed="identify:signal=>ports.reload.identify(signal,failureStreak.count>=policy.sliceRestartSameCauseMaximum),replace"
        out=merge(replaced(ours,identify,changed),replaced(base,identify,changed),theirs)
        if out is None or out.decode().count(changed)!=1 or b"lets every plan with an awaiting consumer run" not in out: raise SystemExit("host: a side was lost")
        return out
    if path==mounts:
        tokens="tokens:readonly RustTokenV1[]=rustTokensV1(source)"
        out=replaced(theirs,"export function moduleMountsV1(source:string):readonly ModuleMountV1[]{\n return moduleDeclarationsV1(source).filter","export function moduleMountsV1(source:string,"+tokens+"):readonly ModuleMountV1[]{\n return moduleDeclarationsV1(source,tokens).filter")
        out=replaced(out,"export function moduleDeclarationsV1(source:string):readonly ModuleDeclarationV1[]{\n const tokens=rustTokensV1(source),found","export function moduleDeclarationsV1(source:string,"+tokens+"):readonly ModuleDeclarationV1[]{\n const found")
        left=replaced(ours,"(source:string,"+tokens+"):readonly ModuleMountV1[]{\n const found","(source:string):readonly ModuleMountV1[]{\n const tokens=rustTokensV1(source),found")
        if left!=base: raise SystemExit("module-paths: live changed more than the signature")
        return out
    raise SystemExit("no clean merge: "+path)
if projections(read(root+catalogue))!=(read(root+runtime),read(root+help_)): raise SystemExit("live projections do not follow from the live catalogue")
now={}
for layer in ("round-record-5a8-stage","b7-2-source-stage"):
    manifest=json.load(open(S+layer+"/stage.json",encoding="utf-8"));bases=manifest["bases"]
    for path in bases:
        below=now[path] if path in now else read(root+path);theirs=read(S+layer+"/tree/"+path)
        if path in manifest.get("deletes",[]):
            if digest(below) not in (bases[path],None): raise SystemExit("deleted file moved on: "+path)
            now[path]=None;continue
        if theirs is None: raise SystemExit("no content: "+path)
        if below==theirs or digest(below)==bases[path]: now[path]=theirs;continue
        if path in (runtime,help_): now[path]=None;continue
        base=next((data for data in (read(S+layer+"/base/"+str(bases[path])),read(S+layer+"/base/"+path)) if digest(data)==bases[path]),None)
        if None in (base,below): raise SystemExit("no base: "+path)
        clean=merge(below,base,theirs);now[path]=clean or resolve(path,below,base,theirs)
        if now[path] in (below,theirs): raise SystemExit("a side was lost: "+path)
        print("three-way" if clean else "resolved",layer,path.split("library/")[-1])
now[runtime],now[help_]=projections(now[catalogue])
shutil.rmtree(target,ignore_errors=True);os.makedirs(target+"/tree");bases,deletes={},[]
for path,data in sorted(now.items()):
    live=read(root+path)
    if data==live: continue
    bases[path]=digest(live)
    if data is None: deletes.append(path);continue
    os.makedirs(os.path.dirname(target+"/tree/"+path),exist_ok=True);open(target+"/tree/"+path,"wb").write(data)
    if live is not None: os.makedirs(target+"/base",exist_ok=True);open(target+"/base/"+bases[path],"wb").write(live)
json.dump({"version":1,"id":"b7-2-live-check-stage","lane":"agent","title":"Check only: round-record-5a8 and b7-2 on the live tree with 5a8","bases":bases,"deletes":deletes},open(target+"/stage.json","w",encoding="utf-8"),ensure_ascii=False,indent=1)
print(len(bases),"paths,",len(deletes),"deletions")
