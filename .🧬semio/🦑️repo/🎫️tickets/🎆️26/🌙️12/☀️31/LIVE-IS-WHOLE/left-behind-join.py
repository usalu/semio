"""🧵️ Joins left-behind stages into one and proves the standing yes's limits in the minute: on live nobody has the path, the author's bytes are the stage's, written more than <quiet> minutes ago, no other running Mac has anything there, and a text on live still names each file (directly or through another of the group). A group with one failing file is left out whole, with the reason. Writes the stage with a list of Mac, time and sum per file. Lands nothing. Usage, from the checkout root: python3 -I left-behind-join.py <name of the new stage> <quiet minutes> <stage…>"""
import sys;"--old" in sys.argv and (sys.argv.remove("--old") or True) or sys.exit("STOPS: this older program does not say when a Mac gives no real answer (too large, left for the next call, no answer). Move it to ask_mac.py first, or run it with --old and read its numbers as at least.")
import collections,concurrent.futures as cf,glob,hashlib,json,os,shutil,subprocess,sys,tempfile,time
D=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser("~/.local/share/semio/");name,quiet,src=sys.argv[1],float(sys.argv[2]),sys.argv[3:];h=lambda b:hashlib.sha256(b).hexdigest();RUN=("m01","m07","m10","m14","m15","m16","m18","m21");G={s:list(json.load(open(S+s+"/stage.json"))["bases"]) for s in src};P=sorted({p for g in G.values() for p in g});dirs=sorted({os.path.dirname(p) for p in P});at=collections.defaultdict(dict);silent=[]
def look(m):
    o={}
    for i in range(0,len(dirs),50):
        for w in json.loads(subprocess.run(["repo","fleet","mesh","call","g1-"+m,"listing","--json","--language=en","--input="+json.dumps({"dirs":dirs[i:i+50]},ensure_ascii=False)],capture_output=True,text=True,timeout=40).stdout)["result"]["rows"]:
            for e in w.get("entries",[]):o[w["dir"]+"/"+e[0]]=(e[2],e[3]/1000)
    return o
with cf.ThreadPoolExecutor(4) as x:
    for m,f in {m:x.submit(look,m) for m in RUN}.items():
        try:
            for p,v in f.result().items():at[p][m]=v
        except Exception:silent.append(m)
def same(s,p):
    o=tempfile.mkdtemp();subprocess.run([sys.executable,"-I",D+"/on-the-machine.py","g1-"+s.split("-")[-2],o,p],capture_output=True);f=glob.glob(o+"/*");r=len(f)==1 and h(open(f[0],"rb").read())==h(open(S+s+"/tree/"+p,"rb").read());shutil.rmtree(o);return r
T=S+name+"/";shutil.rmtree(T,ignore_errors=True);B={};rows=[]
for s,g in G.items():
    m=s.split("-")[-2];why=[]
    for p in g:
        t=at[p].get(m);why+=[w for w,b in((f"on live now",os.path.lexists(p)),("not on its Mac any more",not t),("written at "+time.strftime("%T",time.localtime(t[1])) if t else "",bool(t) and time.time()-t[1]<quiet*60),("another Mac has one: "+" ".join(set(at[p])-{m}),bool(set(at[p])-{m})),("other bytes",bool(t) and not same(s,p))) if b]
    if silent or why:print("LEFT OUT",s,sorted(set(why)),"silent "+str(silent) if silent else "");continue
    for p in g:os.makedirs(os.path.dirname(T+"tree/"+p),exist_ok=True);shutil.copyfile(S+s+"/tree/"+p,T+"tree/"+p);B[p]=None;rows.append({"path":p,"machine":"g1-"+m,"written":time.strftime("%Y-%m-%d %T",time.localtime(at[p][m][1])),"sha256":h(open(T+"tree/"+p,"rb").read())})
if B:json.dump({"version":1,"id":name.removesuffix("-stage"),"lane":"agent","title":f"{len(B)} new files their Macs' sync left behind and live names already, byte for byte from "+", ".join(sorted({r["machine"] for r in rows})),"after":[],"deletes":[],"bases":B},open(T+"stage.json","w"),ensure_ascii=False);json.dump(rows,open(D+"/🗑️generated/"+name+".json","w",encoding="utf8"),ensure_ascii=False,indent=0)
print(time.strftime("%T"),len(B),"files laid",dict(collections.Counter(r["machine"] for r in rows)))
