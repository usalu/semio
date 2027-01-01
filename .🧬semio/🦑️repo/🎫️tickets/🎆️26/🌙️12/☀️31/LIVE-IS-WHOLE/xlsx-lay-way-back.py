"""↩️ Lays the way back for XLSX as a CHECK-ONLY stage from 🗑️generated/xlsx-state.json (xlsx-state-at.py): files that changed since get their earlier text; files that came since stay where they are, since nobody names them then, and are listed as later deletions. Says by name which earlier source still names a file that came since, and writes the losses of the other authors to 🗑️generated/xlsx-losses.md. Usage, from the checkout root: python3 -I xlsx-lay-way-back.py"""
import collections,glob,json,os,re,shutil,subprocess,time
D=os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/";R=json.load(open(D+"xlsx-state.json"));T=os.path.expanduser("~/.local/share/semio/xlsx-way-back-CHECK-ONLY-stage/");B="/Users/Shared/semio-store/v1/blobs/";X="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/";shutil.rmtree(T,ignore_errors=True);os.makedirs(T+"tree");bases={};came=[]
data=lambda b:subprocess.run(["git","cat-file","blob",b[4:]],capture_output=True).stdout if b.startswith("git ") else open(glob.glob(B+b[:2]+"/"+b+"*")[0],"rb").read()
for p,(a,b,o,t) in R.items():
    if p.endswith("/.DS_Store"):continue
    if a is None:came.append(p);continue
    bases[p]=b;os.makedirs(os.path.dirname(T+"tree/"+p),exist_ok=True);open(T+"tree/"+p,"wb").write(data(a))
json.dump({"version":1,"id":"xlsx-way-back-CHECK-ONLY","lane":"agent","title":"CHECK ONLY: XLSX's sources as on live on 27 December, 04:35; the files that came since would go later","after":[],"deletes":[],"bases":bases},open(T+"stage.json","w"),ensure_ascii=False)
C=set(came);use=[];miss=[];n=0
for f in subprocess.run(["git","-c","core.quotepath=off","ls-files","--",X],capture_output=True,text=True).stdout.split("\n"):
    if not f.endswith(".rs") or f in C:continue
    p=T+"tree/"+f if f in bases else f
    if not os.path.isfile(p):continue
    n+=1
    for q in re.findall(r'#\[path *= *"([^"]+\.rs)"\]',open(p,encoding="utf8").read()):
        x=os.path.normpath(os.path.dirname(f)+"/"+q)
        if x in C:use.append((f[len(X)+40:],x[len(X)+40:]))
        elif not os.path.isfile(x) and x not in bases:miss.append((f[len(X)+40:],q))
G=collections.defaultdict(list)
for p,(a,b,o,t) in sorted(R.items()):
    if o not in("g1-m11","g1-server",""):G[o].append(f"| {time.strftime('%d %b %H:%M',time.localtime(t))} | {'new file' if not a else 'changed' if b else 'deleted'} | {p[len(X):].replace('🏅️standards/🔖️ecma-376/🪆️subsets/','…/')} |")
open(D+"xlsx-losses.md","w",encoding="utf8").write("\n".join(f"\n**{m}: {len(v)} files**\n\n| Last sent | What | File |\n|---|---|---|\n"+"\n".join(v) for m,v in sorted(G.items())))
print(len(bases),"files get their earlier text,",len(came),"came since |",n,"sources read | still name one that came since:",len(use),use[:5],"| name one that is nowhere:",len(miss),miss[:5]);print("others lose:",{m:len(v) for m,v in G.items()});print("manifests",[p[len(X)+40:-27] for p in bases if p.endswith("Cargo.toml")],"locks",[p for p in bases if p.endswith("Cargo.lock")])
