"""H162: proof overlay of staged files inside the ticket folder, run on idle workers only.
usage: proof.py <label> <spec.json>; spec {"stages":[tree dirs],"files":[checkout-rel staged paths],"tests":[subset of files],"tail":N}
Staged files are copied to proof/<label>/<n>/<basename>; relative imports of other staged files point at their copies, every other one at the live file; import.meta.dir/path/url keep naming the live location."""
import json,os,re,subprocess,shutil,sys
R="/Users/ueli/Documents/semio"
G=R+"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
label,spec=sys.argv[1],json.load(open(sys.argv[2]))
OUT=G+"/🧰️scripts/H162/proof/"+label
O=G+"/wave-1127/🗑️generated/H162"
def staged(rel):
    for s in spec["stages"]:
        p=os.path.join(s,"tree",rel)
        if os.path.exists(p): return p
    return R+"/"+rel
where={f:OUT+"/%d/%s"%(i,os.path.basename(f)) for i,f in enumerate(spec["files"])}
rx=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
shutil.rmtree(OUT,ignore_errors=True)
try:
    for f,dest in where.items():
        text=open(staged(f),encoding="utf8").read(); base=os.path.dirname(R+"/"+f)
        def sub(m):
            tgt=os.path.relpath(os.path.normpath(os.path.join(base,m.group(2))),R)
            final=where.get(tgt,R+"/"+tgt)
            r=os.path.relpath(final,os.path.dirname(dest)); r=r if r.startswith(".") else "./"+r
            return m.group(1)+r+m.group(3)
        text=rx.sub(sub,text)
        d=json.dumps(base,ensure_ascii=False)
        text=re.sub(r"import\.meta\.dirname",d,text);text=re.sub(r"import\.meta\.filename",json.dumps(R+"/"+f,ensure_ascii=False),text);text=re.sub(r"import\.meta\.dir(?![a-z])",d,text).replace("import.meta.path",json.dumps(dest if spec.get("selfpath") else R+"/"+f,ensure_ascii=False)).replace("import.meta.url",json.dumps("file://"+R+"/"+f,ensure_ascii=False))
        os.makedirs(os.path.dirname(dest),exist_ok=True); open(dest,"w",encoding="utf8").write(text)
    tests=[os.path.relpath(where[t],R) for t in spec["tests"]]
    out=O+"/proof-"+label+".jsonl"
    if os.path.exists(out): os.remove(out)
    env=dict(os.environ,BUN_RUNTIME_TRANSPILER_CACHE_PATH="0")
    import time
    for rnd in range(spec.get("rounds",8)):
        subprocess.run(["bun",G+"/🧰️scripts/H128/offload-census.ts",out,str(spec.get("budget",420)),str(2)],input=("\n".join(tests)+"\n").encode(),cwd=R,env=env)
        ran={json.loads(l)["file"] for l in open(out) if json.loads(l)["kind"]=="ran"}
        if all(x in ran for x in tests): break
        time.sleep(20)
    inv={os.path.relpath(v,R):k for k,v in where.items()}
    last={}
    for l in open(out):
        r=json.loads(l); last[r["file"]]=r
    for r in last.values():
        print(r["kind"],r.get("status"),"pass",r.get("pass"),"fail",r.get("fail"),r.get("origin"),inv.get(r["file"],r["file"])[-70:],(r.get("detail") or "")[:120])
        if r.get("status")!="passed": print((r.get("tail") or "")[-int(spec.get("tail",2500)):])
finally:
    if not spec.get("keep"): shutil.rmtree(OUT,ignore_errors=True)
