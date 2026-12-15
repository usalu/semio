import os,glob,json,subprocess,sys,hashlib,time
ROOT=__import__("os").environ.get("SEMIO_ROOT","/Users/ueli/Documents/semio")+""
S="/Volumes/semio-store/v1"
OUT=ROOT+"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🔁️replica-handover"
base="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/"
paths=["🔁️replica/⚙️engine/🦀️.rs","🔁️replica/⚙️engine/🧪️tests/🦀️.rs","🔁️replica/🟦️.ts","🔁️replica/🛬️engine-follow/🦀️.rs","🔁️replica/🛬️materialise/🟦️.ts","🔁️replica/🧪️tests/♻️retirement-lift.ts","🔁️replica/📇️book/🟦️.ts","🔁️replica/🏃️daemon/🔄️update/🦀️.rs","🎣️tiers/🦀️.rs","🎣️tiers/🟦️.ts","🎣️tiers/🧬️schema/🔣️.json","🎣️tiers/🧪️tests/🦀️.rs","🎣️tiers/🧪️tests/🟦️.ts","🎣️tiers/🧪️tests/🐍️.py","🎣️tiers/🧪️tests/🧫️fixtures/🔣️.json","@🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate/🔌️probe/🟦️.ts","@🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate/🧬️schema/🔣️.json","@🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate/🔌️probe/🧪️tests/🟦️.ts","@🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate/🔌️probe/🧪️tests/🧫️fixtures/🔣️.json"]
full=lambda p:p[1:] if p.startswith("@") else base+p
best={}
for o in os.listdir(S+"/origins"):
    for sg in glob.glob(f"{S}/origins/{o}/segments/*"):
        for line in open(sg,encoding="utf8",errors="ignore"):
            for p in paths:
                if '"path":"'+full(p)+'"' in line:
                    try:e=json.loads(line)
                    except: continue
                    if e["path"]==full(p) and e["operation"]=="put" and (p not in best or e["hlc"]>best[p][0]): best[p]=(e["hlc"],o,e["sha256"])
stamp=time.strftime("%Y%m%d-%H%M%S")
os.makedirs(OUT,exist_ok=True)
scratch=ROOT+"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-replica-2/handover-base"
os.makedirs(scratch,exist_ok=True)
diff=""
table=[]
for i,p in enumerate(paths):
    work=ROOT+"/"+full(p)
    basefile=f"{scratch}/{i:02d}"
    if p in best:
        hlc,origin,sha=best[p]
        blob=f"{S}/blobs/{sha[:2]}/{sha}"
        open(basefile,"wb").write(open(blob,"rb").read())
    else:
        hlc,origin,sha="-","git-HEAD",hashlib.sha256(subprocess.run(["git","-C",ROOT,"show","HEAD:"+full(p)],capture_output=True).stdout).hexdigest()
        open(basefile,"wb").write(subprocess.run(["git","-C",ROOT,"show","HEAD:"+full(p)],capture_output=True,check=True).stdout)
    r=subprocess.run(["diff","-u","--label","a/"+full(p),"--label","b/"+full(p),basefile,work],capture_output=True)
    changed=r.returncode==1
    table.append((p,origin,hlc,sha[:12],changed,r.stdout.count(b"\n+")-1,r.stdout.count(b"\n-")-1))
    if changed: diff+=r.stdout.decode("utf8")
dname=f"handover-{stamp}-pieces-against-g1-server-head.diff"
open(f"{OUT}/{dname}","w",encoding="utf8").write(diff)
json.dump(table,open(f"{OUT}/handover-{stamp}-bases.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
print(dname)
for row in table: print(row)
