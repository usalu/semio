import os,glob,json,re,subprocess,shutil,tempfile
ROOT=os.environ.get("SEMIO_ROOT",__import__("os").environ.get("SEMIO_ROOT","/Users/ueli/Documents/semio")+"")
S=os.environ.get("SEMIO_STORE","/Volumes/semio-store/v1")
HERE=os.path.dirname(os.path.abspath(__file__))
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/"
ROWS=[("🦀️.rs","3167376b99"),("🟦️.ts","45d86b8d6e"),("🧬️schema/🔣️.json","ee847f06d4"),("🧪️tests/🦀️.rs","adf4ef9397"),("🧪️tests/🟦️.ts","1d0ea34876"),("🧪️tests/🐍️.py","00ef93451c"),("🧪️tests/🧫️fixtures/🔣️.json","2d57e046de")]
def blob(sha):return glob.glob(f"{S}/blobs/{sha[:2]}/{sha}*")[0]
def resolve(p,out,head,anc,mine):
    s=open(out,encoding="utf8").read()
    block=r"<<<<<<< out\n(.*?)=======\n(.*?)>>>>>>> mine\n"
    if p=="🧬️schema/🔣️.json":
        s=re.sub(block,lambda m:m.group(1)+m.group(2),s,flags=re.S);json.loads(s);return s
    if p=="🧪️tests/🟦️.ts":
        return re.sub(block,lambda m:m.group(1).replace("probationPutVerdictV1,","probationPutVerdictV1,unprovenRevertIsStaleV1,incomingFateV1,",1),s,flags=re.S)
    if p=="🧪️tests/🧫️fixtures/🔣️.json":
        h=json.load(open(head,encoding="utf8"));m=json.load(open(mine,encoding="utf8"))
        for k in ("unprovenReverts","incomingFates"):h[k]=m[k]
        return json.dumps(h,indent=1,ensure_ascii=False)+"\n"
    return None
heads={}
for sg in glob.glob(S+"/origins/*/segments/*"):
    for l in open(sg,encoding="utf8",errors="ignore"):
        for p,_ in ROWS:
            if '"path":"'+B+p+'"' in l:
                try:e=json.loads(l)
                except:continue
                if e["path"]==B+p and (p not in heads or e["hlc"]>heads[p]["hlc"]):heads[p]=e
bad=0
for i,(p,anc) in enumerate(ROWS,1):
    e=heads[p]
    if e["operation"]!="put":print("head is not a put",p);bad+=1;continue
    head=blob(e["sha256"]);text=open(head,encoding="utf8").read()
    patch=f"{HERE}/tiers-pieces/0{i}.patch"
    added=[l[1:] for l in open(patch,encoding="utf8").read().split("\n") if l.startswith("+") and not l.startswith("+++") and l[1:].strip()]
    if all(a in text for a in added):print("already in head",p,e["hlc"]);target=head
    else:
        with tempfile.TemporaryDirectory() as d:
            mine=d+"/mine";shutil.copy(blob(anc),mine)
            r=subprocess.run(["patch","-s",mine,patch],capture_output=True,text=True)
            if r.returncode!=0:print("PIECES DO NOT APPLY TO ANCESTOR",p);bad+=1;continue
            out=d+"/out";shutil.copy(head,out)
            r=subprocess.run(["git","merge-file","-L","out","-L","anc","-L","mine",out,blob(anc),mine],capture_output=True,text=True)
            if r.returncode!=0:
                fixed=resolve(p,out,head,blob(anc),mine)
                if fixed is None or "<<<<<<<" in fixed:print("CONFLICT",p,r.returncode);bad+=1;continue
                open(out,"w",encoding="utf8").write(fixed)
            keep=ROOT+"/"+B+p+".merged";shutil.copy(out,keep);target=keep;print("merged onto head",p,e["hlc"])
    dest=ROOT+"/"+B+p
    if subprocess.run(["cmp","-s",dest,target]).returncode!=0:shutil.copyfile(target,dest)
    if target.endswith(".merged"):os.remove(target)
print("bad",bad)
