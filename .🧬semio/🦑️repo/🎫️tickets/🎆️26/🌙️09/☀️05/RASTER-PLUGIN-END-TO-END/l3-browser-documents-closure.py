import os, re, subprocess, pathlib, tempfile, collections
LIVE="/Users/ueli/Documents/semio"; L3="/private/tmp/l3"
M="🧰️framework/🛍️products/💻️os/🔨️modules"
S=M+"/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost"
def rd(root,p):
    try: return open(os.path.join(root,p),"rb").read()
    except OSError: return None
def head(p):
    r=subprocess.run(["git","-C",LIVE,"show",f"HEAD:{p}"],capture_output=True); return r.stdout if r.returncode==0 else None
seeds=[]
for d in [S+"/🗃️browser-documents",S+"/🗂️local-documents",M+"/🏪️store/👷️worker/📁️folder"]:
    for r,_,fs in os.walk(os.path.join(LIVE,d)):
        for f in fs: seeds.append(os.path.relpath(os.path.join(r,f),LIVE))
pat=re.compile(rb"(?:from\s+|import\(\s*|import\s+)[\"'](\.{1,2}/[^\"']+)[\"']")
FEATURE=("🗃️browser-documents","🗂️local-documents","📁️folder/🌐️browser","sharedBrowserFolderV1","BrowserDocumentsV1","releasedDocumentsV1","browserOnlyShellV1","BrowserFolder")
# direct users of the feature
for r,ds,fs in os.walk(os.path.join(LIVE,M)):
    ds[:]=[d for d in ds if d!="node_modules"]
    for f in fs:
        if f.endswith((".ts",".tsx")) and "🧪️" not in r:
            p=os.path.relpath(os.path.join(r,f),LIVE); t=rd(LIVE,p).decode("utf-8","replace")
            if any(k in t for k in FEATURE): seeds.append(p)
done={}; queue=list(dict.fromkeys(seeds))
while queue:
    p=queue.pop()
    if p in done: continue
    live, l3 = rd(LIVE,p), rd(L3,p)
    if live is None: done[p]="gone"; continue
    if l3==live: done[p]="same"; continue
    if l3 is None: kind="new"
    else:
        base=head(p)
        if base==l3: kind="take-live"
        elif base==live: kind="keep-l3"
        else:
            with tempfile.TemporaryDirectory() as t:
                for n,d in (("o",l3),("b",base or b""),("t",live)): open(f"{t}/{n}","wb").write(d)
                c=subprocess.run(["git","merge-file","-p",f"{t}/o",f"{t}/b",f"{t}/t"],capture_output=True)
            kind=f"merge:{c.returncode}"
    done[p]=kind
    if kind!="keep-l3" and p.endswith((".ts",".tsx")):
        for m in pat.finditer(live):
            q=os.path.normpath(os.path.join(os.path.dirname(p),m.group(1).decode()))
            if rd(LIVE,q) is not None: queue.append(q)
c=collections.Counter(k.split(":")[0] for k in done.values()); print(c)
conf=[(p,int(k.split(":")[1])) for p,k in done.items() if k.startswith("merge:") and int(k.split(":")[1])>0]
print("conflicted files",len(conf),"hunks",sum(n for _,n in conf))
for p,n in sorted(conf,key=lambda x:-x[1])[:25]: print(n, p[-110:])
pathlib.Path("set.txt").write_text("\n".join(f"{k}\t{p}" for p,k in sorted(done.items())))

import shutil
if os.path.exists("tree"): shutil.rmtree("tree")
for p,k in done.items():
    kind=k.split(":")[0]
    if kind in ("same","keep-l3","gone"): continue
    live, l3 = rd(LIVE,p), rd(L3,p)
    if l3 is not None:
        os.makedirs(os.path.dirname("tree/a/"+p),exist_ok=True); open("tree/a/"+p,"wb").write(l3)
    out=live
    if kind=="merge":
        with tempfile.TemporaryDirectory() as t:
            for n,d in (("o",l3),("b",head(p) or b""),("t",live)): open(f"{t}/{n}","wb").write(d)
            out=subprocess.run(["git","merge-file","-p","--diff3","-L","l3","-L","base","-L","live",f"{t}/o",f"{t}/b",f"{t}/t"],capture_output=True).stdout
    os.makedirs(os.path.dirname("tree/b/"+p),exist_ok=True); open("tree/b/"+p,"wb").write(out)
