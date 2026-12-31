"""❌️ DOES NOT WORK for files whose text is already the head: the program answers same-base (🏛️authority/🦀️.rs:44). Kept as a note. 🔂️ Asks the hub's sync to publish live's present text of some files once more, unchanged, so that they become the newest and are applied first by the other machines (today's sync applies source newest first). NEEDS THE WORD OF THE COORDINATING SESSION; without --write it only shows the requests. Only for a path whose newest journal entry is a put with exactly live's bytes; anything else is left out and named. One request file per path in the authority folder, as reassert-head.py does it. Usage: python3 -I publish-again.py <list.json> [--only=<n>] [--write]"""
import glob,hashlib,json,os,sys,time
L="/Users/ueli/Documents/semio/";P=json.load(open(sys.argv[1],encoding="utf8"));n=next((int(a[7:]) for a in sys.argv if a.startswith("--only=")),len(P));P=P[:n];os.chdir(L);E={}
want={p.encode() for p in P}
for f in glob.glob("/Users/Shared/semio-store/v1/origins/g1-*/segments/*.jsonl"):
    for l in open(f,"rb"):
        i=l.find(b'"path":"')
        if i>=0 and l[i+8:l.find(b'"',i+8)] in want:
            d=json.loads(l);E[d["path"]]=max(E.get(d["path"],("",)),(d["hlc"],d.get("operation"),d.get("sha256"),f.split("/")[6]))
Q=json.load(open("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏛️authority/🧬️schema/🔣️.json"))["definitions"]["Policy"]["const"];rows=[];now=int(time.time()*1000)
for k,p in enumerate(P):
    h=hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None;e=E.get(p)
    if not h or not e or e[1]!="put" or e[2]!=h:print("LEFT OUT",p[-80:],"| live",str(h)[:8],"head",e and (e[1],str(e[2])[:8],e[3]));continue
    rows.append({"version":1,"path":p,"sha256":h,"base":h,"hlc":e[0],"origin":e[0][21:],"atMs":now+k})
print(len(rows),"of",len(P),"could be asked for; folder",Q["directory"],"suffix",Q["suffix"]);print(json.dumps(rows[0],ensure_ascii=False) if rows else "")
if "--write" in sys.argv:
    for r in rows:
        a,b=(os.path.join(Q["directory"],x+f"{r['atMs']}-again{Q['suffix']}") for x in ("","."))
        with open(b,"w",encoding="utf8") as f:f.write(json.dumps(r,ensure_ascii=False)+"\n")
        os.rename(b,a)
    print(time.strftime("%T"),"requested",len(rows))
