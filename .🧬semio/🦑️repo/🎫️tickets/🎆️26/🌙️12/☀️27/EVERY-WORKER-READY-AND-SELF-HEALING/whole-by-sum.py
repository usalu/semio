"""🧮️ The whole look at a Mac BY SUM: takes the newest list of all its files (of `secure-unsent.py look`), asks the Mac for the sum of every file the gate can read, and compares it with live. A text that differs counts as sent only when a journal names exactly this path with exactly this sum, or the same sum for a path outside the tickets. Everything else is copied to the hub and proven by its sum. What live's rules ignore is compared too, when its folder was listed. Files too large for the gate are named with the sizes the journals know for their path. Reads only on the Mac; the sums of live are remembered by size and time.
Result: `own-texts-record/<mac>.by-sum.tsv` (path, sum, time, bytes, state) and one line of counts. Two steps, because only the second reads much on the hub: `<m15> 3 ask` asks the Mac and keeps the sums; `<m15>` then compares, to be run in the hub's one place (hub-place.py, fast-landings). Usage: whole-by-sum.py <m15> [<calls at a time> [ask] [likely]] | test. `likely` takes only the files most likely written on that Mac itself (`alone`), a fifth to a quarter of all"""
import collections,concurrent.futures as c,glob,gzip,hashlib,importlib.util,json,os,pickle,subprocess,sys,time
L="/Users/ueli/Documents/semio/";R=os.path.expanduser("~/.local/share/semio/own-texts-record/");KEPT=R+"live-sums.pickle";MOST=1<<20;FLOOR=12
def program():
    sys.dont_write_bytecode=True;s=importlib.util.spec_from_file_location("secure_unsent",os.path.join(os.path.dirname(os.path.abspath(__file__)),"secure-unsent.py"));u=importlib.util.module_from_spec(s);s.loader.exec_module(u);return u
def verdict(path,sum_,size,live,journal,anywhere,sizes):
    """⚖️ The state of one text; `journal`: pairs of path and sum, `anywhere`: sums sent for a path outside the tickets, `sizes`: path to the sizes ever sent."""
    if sum_ is None:return "too large, a journal knows this size" if size in sizes.get(path,()) else "TOO LARGE, size in no journal"
    if len(sum_)!=64:return "NOT READ: "+sum_
    if sum_==live:return "same as live"
    if (path,sum_) in journal:return "sent, this path"
    return "sent, another path" if sum_ in anywhere else "NOWHERE"
def alone(m,files,puts):
    """🧭️ The files most likely written on this Mac itself: not within half an hour after another Mac sent this path with this size, and not in a minute in which more than 300 files were written at once."""
    minute=collections.Counter(int(t//60) for _,t in files.values());out=set()
    for p,(n,t) in files.items():
        if minute[int(t//60)]<=300 and not any(-5<=t-a<=1800 and b==n and o!="g1-"+m for a,b,o in puts.get(p,())):out.add(p)
    return out
def room(m):
    try:return json.load(open(f"/Users/Shared/semio-store/v1/origins/g1-{m}/host.json"))["disk"]["freeBytes"]/2**30
    except (OSError,ValueError,KeyError):return 0
def sums(m,paths,calls,files):
    """🧮️ Path to the Mac's sum, or the reason there is none. Each answer is kept at once under path, size and time, so a run that was broken off goes on where it was."""
    store=f"{R}g1-{m}.sums.tsv";known={}
    if os.path.isfile(store):
        for l in open(store,encoding="utf8"):
            w=l.rstrip("\n").split("\t")
            if len(w)==4 and files.get(w[0])==(int(w[1]),float(w[2])):known[w[0]]=w[3]
    out={p:known[p] for p in paths if p in known};paths=[p for p in paths if p not in known];print(time.strftime("%T"),m,len(out),"known from before,",len(paths),"to ask",flush=True);keep=open(store,"a",encoding="utf8")
    def ask(part):
        got={};todo=list(part);misses=0
        while todo and misses<4:
            try:
                q=subprocess.run(["repo","fleet","mesh","call","g1-"+m,"read","--json","--language=en","--input=-"],input=json.dumps({"paths":todo,"digests":True},ensure_ascii=False).encode(),capture_output=True,timeout=180,cwd=L).stdout.decode();r=json.JSONDecoder().raw_decode(q[q.find("{"):])[0]["result"]
            except(ValueError,KeyError,subprocess.TimeoutExpired):misses+=1;time.sleep(3*misses);continue
            for x in r["rows"]:got[x["path"]]=x.get("sha256") or str(x.get("error"))
            rest=r.get("rest") or []
            if len(rest)>=len(todo):misses+=1;continue
            todo=rest
        return {p:got.get(p,"no answer") for p in part}
    P=[paths[i:i+200] for i in range(0,len(paths),200)];t=time.time();first=len(out)
    with c.ThreadPoolExecutor(calls) as e:
        for i,g in enumerate(e.map(ask,P)):
            out.update(g);keep.writelines(f"{p}\t{files[p][0]}\t{files[p][1]}\t{x}\n" for p,x in g.items() if len(x)==64);keep.flush()
            if room(m)<FLOOR:print(time.strftime("%T"),m,"ENDS: only",round(room(m),2),"GiB free; what was read is kept",flush=True);e.shutdown(wait=False,cancel_futures=True);return None
            if i%50==49:print(time.strftime("%T"),m,len(out)-first,"of",len(paths),round(time.time()-t),"s",flush=True)
    return out
def live(paths):
    """🏠️ Path to live's sum (None: not there), taken from memory while size and time are the same. Only this part runs at the lowest priority for processor and disk: the questions to the Mac would take 80 seconds instead of two (measured 2 January 2027, 10:57), and they load the hub little."""
    try:K=pickle.load(open(KEPT,"rb"))
    except (OSError,EOFError,pickle.UnpicklingError):K={}
    def one(p):
        try:s=os.lstat(L+p)
        except OSError:return p,None
        k=K.get(p)
        if k and k[0]==s.st_size and k[1]==s.st_mtime_ns:return p,k
        try:return p,(s.st_size,s.st_mtime_ns,hashlib.sha256(open(L+p,"rb").read()).hexdigest())
        except OSError:return p,None
    low=lambda way:subprocess.run(["taskpolicy",way,"-p",str(os.getpid())],capture_output=True)
    low("-b")
    try:
        with c.ThreadPoolExecutor(6) as e:G=dict(e.map(one,paths,chunksize=500))
    finally:low("-B")
    K.update({p:k for p,k in G.items() if k});t=KEPT+f".{os.getpid()}";pickle.dump(K,open(t,"wb"));os.replace(t,KEPT);return {p:k and k[2] for p,k in G.items()}
def journals():
    J=set();A=set();S=collections.defaultdict(set);W=collections.defaultdict(list)
    for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
        if "/._" in f:continue
        for l in open(f,encoding="utf8",errors="replace"):
            try:d=json.loads(l)
            except ValueError:continue
            if d.get("operation")=="put" and d.get("path"):
                J.add((d["path"],d.get("sha256")));S[d["path"]].add(d.get("bytes"));W[d["path"]].append((int(d["hlc"][:13])/1000,d.get("bytes"),f.split("/")[6]))
                if "🎫" not in d["path"]:A.add(d.get("sha256"))
    return J,A,S,W
def look(m,calls,ask_only=False,likely=False):
    if room(m)<FLOOR+3:print(time.strftime("%T"),m,"not begun:",round(room(m),2),"GiB free, reading every file costs 2 to 6 GiB there (2 January 2027)");return
    u=program();o=u.own();t=time.time();F=sorted(glob.glob(f"{R}g1-{m}.files-*.tsv.gz"))[-1];T={}
    for l in gzip.open(F,"rt",encoding="utf8"):p,n,w=l.rstrip("\n").split("\t");T[p]=(int(n),int(w)/1000)
    J,A,S,W=journals();own=alone(m,T,W);all_=len(T)
    if likely:T={p:T[p] for p in own}
    order=sorted((p for p in T if T[p][0]<=MOST),key=lambda p:(p not in own,-T[p][1]));print(time.strftime("%T"),m,"list",os.path.basename(F),len(T),"files,",len(T)-len(order),"too large,",len(own),"perhaps written there, these first",flush=True)
    G=sums(m,order,calls,T)
    if G is None:return
    if ask_only:print(time.strftime("%T"),m,"all asked:",len(G),"| now `whole-by-sum.py",m,"3 likely`" if likely else "`","in the hub's place",flush=True);return
    H=live(list(T));V={p:verdict(p,G.get(p),T[p][0],H[p],J,A,S) for p in T};open_=[p for p in T if V[p]=="NOWHERE"];rows=[]
    if open_:
        u.ignored=lambda P:set();o.carried=lambda s,**k:set();rows=u.keep(m,[(p,T[p][0],T[p][1],"by sum") for p in open_],o,skip=lambda P:set())
    with open(f"{R}g1-{m}.by-sum.tsv","w",encoding="utf8") as h:
        for r in rows:h.write("\t".join((r[0],r[1],time.strftime("%d.%m.%Y %T",time.localtime(r[2])),str(r[3]),r[4]))+"\n")
        for p in sorted(T):
            if V[p] not in("same as live","NOWHERE"):h.write("\t".join((p,G.get(p) or "",time.strftime("%d.%m.%Y %T",time.localtime(T[p][1])),str(T[p][0]),V[p]))+"\n")
    print(time.strftime("%T"),m,f"only the {len(T)} likely ones of {all_}:" if likely else "whole:",dict(collections.Counter(V.values())),"| of NOWHERE:",dict(collections.Counter(r[4] for r in rows)),"|",round(time.time()-t),"s",flush=True)
def test():
    J={("a","1"*64),("🎫/x","2"*64)};A={"1"*64};S={"big":{9}};X=alone("m9",{"mine":(3,1e9),"got":(3,1e9),"back":(3,1e9)}|{f"b{i}":(1,2e9) for i in range(301)},{"got":[(1e9-60,3,"g1-m8")],"back":[(1e9-60,3,"g1-m9")],"mine":[(1e9-60,4,"g1-m8")]});assert X=={"mine","back"},X;v=lambda *x:verdict(*x,J,A,S)
    assert v("a","1"*64,1,"3"*64)=="sent, this path" and v("b","1"*64,1,None)=="sent, another path" and v("🎫/x","2"*64,1,None)=="sent, this path"
    assert v("🎫/copy","2"*64,1,None)=="NOWHERE" and v("a","4"*64,1,"3"*64)=="NOWHERE" and v("a","4"*64,1,"4"*64)=="same as live"
    assert v("big",None,9,None).startswith("too large") and v("big",None,8,None).startswith("TOO LARGE") and v("a","escape",1,None)=="NOT READ: escape";print("all good")
if __name__=="__main__":test() if sys.argv[1]=="test" else look(sys.argv[1],int(sys.argv[2]) if len(sys.argv)>2 else 3,"ask" in sys.argv[3:],"likely" in sys.argv[3:])
