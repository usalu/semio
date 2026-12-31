"""🔎️ Asks a machine whether the files of <m>-reasons.json (one reason) still have the text of its saved copy, and since when. Writes the unchanged ones that were not written in the last 30 minutes to <m>-quiet.json. Usage: python3 -u -I still-same.py <m03> <reason starts with>"""
import collections,json,os,sqlite3,sys,time
C=os.path.dirname(os.path.abspath(__file__));m,why=sys.argv[1:3];L=os.path.expanduser("~/.local/share/semio/");s=open(C+"/missing-now.py",encoding="utf8").read().rsplit("\nmain()",1)[0];b={"__name__":"m","__file__":C+"/missing-now.py"};exec(compile(s,"m","exec"),b)
P=[p for r,v in json.load(open(L+m+"-reasons.json")).items() if r.startswith(why) for p in v];d=sqlite3.connect(f"file:{L}{m}-unsent.sqlite?mode=ro",uri=True,timeout=60);S={p:d.execute("select sha256 from files where path=?",(p,)).fetchone()[0] for p in P};K=collections.Counter();good={}
for i in range(0,len(P),40):
    _,rows,e=b["ask"]("g1-"+m,P[i:i+40])
    for p in P[i:i+40]:
        r=rows.get(p) or {};k="no answer" if not r else "gone there" if not r.get("sha256") else "changed" if r["sha256"]!=S[p] else "young" if time.time()-r["mtimeMs"]/1000<1800 else "same";K[k]+=1
        if k=="same":good[p]=S[p]
    print(time.strftime("%T"),i+len(P[i:i+40]),"of",len(P),dict(K),e or "",flush=True)
json.dump(good,open(L+m+"-quiet.json","w"),ensure_ascii=False)
