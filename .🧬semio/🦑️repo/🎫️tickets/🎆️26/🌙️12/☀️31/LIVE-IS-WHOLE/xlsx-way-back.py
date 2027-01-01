"""↩️ The way back for XLSX, prepared only: which files g1-m11 has sent since a minute, what stood there before, and who changed them since. Reads the journals, the shared store and live. Writes 🗑️generated/xlsx-way-back.json with one row a file: path, live, sent, before (sum or null for a new file), others since, text at hand. Uses no text of g1-m11 that was never sent. Usage, from the checkout root: python3 -I xlsx-way-back.py [<YYYY-mm-dd HH:MM>, 2026-12-27 16:00]"""
import collections,glob,hashlib,json,os,re,subprocess,sys,time
D=os.path.dirname(os.path.abspath(__file__))+"/";X="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/";since=time.mktime(time.strptime(" ".join(sys.argv[1:3]) or "2026-12-27 16:00","%Y-%m-%d %H:%M"));B="/Users/Shared/semio-store/v1/blobs/";h=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
H=collections.defaultdict(list)
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if os.path.getmtime(f)<since-40*86400:continue
    for l in open(f,encoding="utf8",errors="replace"):
        if "xlsx" not in l:continue
        try:r=json.loads(l)
        except ValueError:continue
        if r.get("path","").startswith(X):H[r["path"]].append((int(r["hlc"].split("-")[0])/1000,f.split("/")[-3],r.get("sha256") or None if r.get("operation")=="put" else None))
rows=[]
for p,E in sorted(H.items()):
    E.sort();k=next((i for i,e in enumerate(E) if e[0]>=since and e[1]=="g1-m11"),None)
    if k is None:continue
    l=h(p);mine={e[2] for e in E[k:] if e[1]=="g1-m11"};before=E[k-1][2] if k else None;others=sorted({(time.strftime("%d %H:%M",time.localtime(e[0])),e[1],(e[2] or "deleted")[:8]) for e in E[k:] if e[1] not in("g1-m11","g1-server") and e[2] not in mine})
    if k==0:
        g=subprocess.run(["git","rev-parse","-q","--verify","50d29c53c11:"+p],capture_output=True,text=True).stdout.strip();before="git "+g if g else None
    rows.append({"path":p,"live":l,"is m11's":bool(l) and l in mine,"before":before,"others":others,"at hand":before is None or before.startswith("git ") or bool(glob.glob(B+before[:2]+"/"+before+"*"))})
json.dump(rows,open(D+"🗑️generated/xlsx-way-back.json","w",encoding="utf8"),ensure_ascii=False,indent=0);C=collections.Counter((r["is m11's"],r["before"] is None,bool(r["others"]),r["at hand"]) for r in rows)
print(len(rows),"files sent by g1-m11 since then");[print(n,"| live is m11's text:",a,"| new file:",b,"| changed by others since:",c,"| earlier text at hand:",d) for (a,b,c,d),n in C.most_common()]
for r in rows:
    if r["others"]:print("OTHERS",r["path"][len(X):][-100:],r["others"][-3:])
