"""📋️ The list for g1-m08, quickly from what is saved: every path whose newest known text on m08 differs from live, with both checksums, times, and whether live's text and m08's text are safe (store or saved copy). No joining, so it takes a minute. Writes m08-would-replace.json and unsent/m08-all.tsv. Usage: python3 -I m08-list-now.py"""
import collections,csv,hashlib,json,os,shutil,sqlite3,time
C=os.path.dirname(os.path.abspath(__file__));L=os.path.expanduser("~/.local/share/semio/");U=L+"unsealed-2026-12-29/";R="/Users/ueli/Documents/semio/";S="/Users/Shared/semio-store/v1/blobs/";d=sqlite3.connect("file:"+L+"m08-unsent.sqlite?mode=ro",uri=True,timeout=60);new={};T={x for x, in d.execute("select sha256 from texts")};F=set(os.listdir(U+"texts"));N={}
for p,s,t in d.execute("select path,sha256,mtime_ms from files"):new[p]=(t,s)
for r in json.load(open(U+"m08.judged.json")):
    if r.get("sha256"):
        N[(r["path"],r["sha256"])]=r.get("text")
        if r["path"] not in new or r["mtimeMs"]>new[r["path"]][0]+1500:new[r["path"]]=(r["mtimeMs"],r["sha256"])
W=L+"m08-way-back-texts/";os.makedirs(W,exist_ok=True);rows=[];c=collections.Counter();out=[]
for p,(t,s) in sorted(new.items()):
    b=open(R+p,"rb").read() if os.path.isfile(R+p) else None;live=hashlib.sha256(b).hexdigest() if b is not None else None
    if live==s:c["same as live"]+=1;continue
    mine="database" if s in T else "texts" if s in F else "folder" if N.get((p,s)) and os.path.isfile(N[(p,s)]) else "store" if os.path.isfile(S+s[:2]+"/"+s) else "NOT SAVED"
    if live is None:c["live has no such file"]+=1
    else:
        c["over another text on live"]+=1
        if os.path.isfile(S+live[:2]+"/"+live) and os.path.getsize(S+live[:2]+"/"+live)==len(b):c["live's text in the store"]+=1
        else:
            c["live's text copied now"]+=1
            open(W+live,"wb").write(b)
        rows.append({"path":p,"live":live,"m08":s,"written":int(t)})
    c["m08's text: "+mine]+=1;out.append((p,s,live or "",time.strftime("%d %b %H:%M",time.localtime(t/1000)),mine))
json.dump({"at":time.time(),"rows":rows},open(L+"m08-would-replace.json","w"),ensure_ascii=False)
with open(C+"/unsent/m08-all.tsv","w") as f:w=csv.writer(f,delimiter="\t");w.writerow(["path","text on m08","live","written there","m08's text saved in"]);w.writerows(out)
print(time.strftime("%T"),"paths known",len(new),dict(c));t=[x for x in rows if "🦑️repo/🔨️modules" in x["path"] or "🏃️process/" in x["path"]];print("over live: tools",len(t),"tickets",sum("🎫️tickets/" in x["path"] for x in rows),"others",len(rows)-len(t)-sum("🎫️tickets/" in x["path"] for x in rows))
