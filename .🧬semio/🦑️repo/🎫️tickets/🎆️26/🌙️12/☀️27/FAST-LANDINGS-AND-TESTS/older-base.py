#!/usr/bin/env python3
"""🧱️ older-base.py [hours] | test: sendings that name the newest text as their base but were built on an OLDER one, so that lines of somebody else go without a word (31 December 2026, 17:17; neither sync notices it). Reads the journals and the store only, each byte once. A QUESTION, NEVER A STOP: in one of two first cases the lines were there in other words. `urgent` only when the sent text is an older one word for word; all others are gathered. For an older text word for word the window of six hours does not hold: sums are compared over fourteen days (25 December: a text of five days before). Sendings of the hub behind which one of our landings stands are left out. arrivals-complete.py asks it every five minutes and keeps `older-base-now.json`; a person or session writes the entry.
Also THE TO AND FRO (live-is-whole, 1 January 2027, 13:36): two Macs send one file in turn, A, B, A, within an hour; `kind` is then `turns`, and it is a finding only when B's text dropped lines that A had just added or A's those of B, since working in turn on purpose looks the same.
And THE STALE BASE, `stale`: a sending that says itself it was built on an older text goes over another Mac's newer one without a word (g1-m01's two lines put the snapshot code back by 110, 1 January 2027, 13:38:41); told with whether both join by themselves, so that we can lay the joined text. That one is a mend of live, no question to anybody.
@see live-is-whole's to-and-fro.py, change-sets' built-on-older.py, whose judgement this is"""
import collections,difflib,glob,hashlib,json,os,subprocess,sys,tempfile,time
STORE="/Users/Shared/semio-store/v1/";SHARE=os.path.expanduser("~/.local/share/semio/");LEAST=8;WINDOW=6*3600e3;LARGE=8<<20
def lines(b):return None if b is None or b"\0" in b[:4000] else collections.Counter(l.strip() for l in b.split(b"\n") if len(l.strip())>3)
def blob(s):
    try:
        p=f"{STORE}blobs/{s[:2]}/{s}";return open(p,"rb").read() if os.path.getsize(p)<=LARGE else None
    except(OSError,TypeError):return None
def judge(V,e,read=blob):
    """⚖️ V: (ms, sum, machine) of the path so far, oldest first; e: the sending. The finding, or None."""
    b=e.get("base");ms=int(e["hlc"][:13]);who=e["hlc"][21:]
    if not b or e.get("operation")!="put" or b==e["sha256"]:return None
    i=next((k for k in range(len(V)-1,-1,-1) if V[k][1]==b),None)
    if i is None or V[i][2]==who or ms-V[i][0]>WINDOW:return None
    new,base=lines(read(e["sha256"])),lines(read(b))
    if new is None or base is None:return None
    size=lambda c:sum(c.values())
    for k in range(i-1,max(-1,i-7),-1):
        old=lines(read(V[k][1])) if V[k][1] and V[k][1]!=b else None
        if not old:continue
        added=base-old;gone=added-new
        if size(added)>=LEAST and size(gone)>=max(LEAST,.8*size(added)) and size(new-old)+size(old-new)<size(new-base)+size(base-new):
            return {"path":e["path"],"atMs":ms,"at":time.strftime("%Y-%m-%d %H:%M:%S",time.localtime(ms/1000)),"sender":who,"author":V[i][2],"authorAt":time.strftime("%Y-%m-%d %H:%M:%S",time.localtime(V[i][0]/1000)),"gone":size(gone),"added":size(added),"base":b,"builtOn":V[k][1],"sent":e["sha256"],"urgent":e["sha256"]==V[k][1],"lines":[l.decode("utf8","replace")[:200] for l in gone][:40]}
    return None
def again(head,known,e,read=blob):
    """⏪️ head: (ms, machine, sum) of the path's newest text; a sending of that same text again is none (the hub, 1 January 2027, 11:04); known: whether the path had the sent text before. The older one comes back word for word over another machine's newest."""
    b,s=e.get("base"),e.get("sha256")
    if e.get("operation")!="put" or not b or not s or b==s or not known or not head or head[1]==e["hlc"][21:] or head[2]==s:return None
    new,base=lines(read(s)),lines(read(b));gone=base-new if new is not None and base is not None else {}
    if sum(gone.values())<LEAST:return None
    ms=int(e["hlc"][:13]);at=lambda x:time.strftime("%Y-%m-%d %H:%M:%S",time.localtime(x/1000));n=sum(gone.values())
    return {"path":e["path"],"atMs":ms,"at":at(ms),"sender":e["hlc"][21:],"author":head[1],"authorAt":at(head[0]),"gone":n,"added":n,"base":b,"builtOn":s,"sent":s,"urgent":True,"lines":[l.decode("utf8","replace")[:200] for l in gone][:40]}
def turns(V,e,read=blob):
    """🏓️ V: the texts before e, oldest first. Whether e is the third of A, B, A within an hour and one dropped what the other had just added; the hub, locks and indexes left out."""
    who=e["hlc"][21:];ms=int(e["hlc"][:13]);W=[v for v in V if v[1]];n=e["path"].rsplit("/",1)[-1]
    if e.get("operation")!="put" or len(W)<2 or n.endswith((".lock","Cargo.lock")) or "index" in n or "g1-server" in(who,W[-1][2]) or W[-1][2]==who or W[-2][2]!=who or ms-W[-2][0]>3600e3 or len({W[-2][1],W[-1][1]})<2:return None
    a,b,c=lines(read(W[-2][1])),lines(read(W[-1][1])),lines(read(e["sha256"]));old=lines(read(W[-3][1])) if len(W)>2 else None
    if None in(a,b,c):return None
    first=(a-old)-b-c if old is not None else collections.Counter();second=(b-a)-c;f,s=sum(first.values()),sum(second.values())
    if max(f,s)<LEAST:return None
    at=lambda x:time.strftime("%Y-%m-%d %H:%M:%S",time.localtime(x/1000));gone=second if s>=f else first
    return {"kind":"turns","path":e["path"],"atMs":ms,"at":at(ms),"sender":who,"author":W[-1][2],"authorAt":at(W[-1][0]),"gone":max(f,s),"added":f+s,"base":W[-1][1],"builtOn":W[-2][1],"sent":e["sha256"],"urgent":False,"lines":[l.decode("utf8","replace")[:200] for l in gone][:40]}
def join(base,newest,sent):
    """🧷️ Both changes together, as git joins them; None when they collide or are no text."""
    if None in(base,newest,sent) or any(b"\0" in x[:4000] for x in(base,newest,sent)):return None
    with tempfile.TemporaryDirectory() as d:
        for n,x in(("sent",sent),("base",base),("newest",newest)):open(d+"/"+n,"wb").write(x)
        r=subprocess.run(["git","merge-file","-p",d+"/newest",d+"/base",d+"/sent"],capture_output=True);return r.stdout if r.returncode==0 else None
def ancestor(a,b,parents):
    """🌳️ The newest text both come from, by the bases each sending named; None when the two lines never meet."""
    seen=[];x=a
    while x and x not in seen:seen.append(x);x=parents.get(x)
    y,done=b,set()
    while y and y not in done:
        if y in seen:return y
        done.add(y);y=parents.get(y)
    return None
def stale(head,e,read=blob,parents={}):
    """🕸️ head: (ms, machine, sum) of the path's newest text. A sending over it that names an older base, and what of the newer text is gone."""
    b,s,who=e.get("base"),e.get("sha256"),e["hlc"][21:]
    if e.get("operation")!="put" or not b or not s or not head or head[1]==who or who=="g1-server" or head[2] in(None,b,s):return None
    N,X,B=read(head[2]),read(s),read(b);n,x=lines(N),lines(X)
    if n is None or x is None:return None
    o=lines(B) if B is not None else None;gone=(n-o if o is not None else n)-x;A=ancestor(head[2],s,parents);j=join(read(A) if A else B,N,X);ms=int(e["hlc"][:13]);at=lambda y:time.strftime("%Y-%m-%d %H:%M:%S",time.localtime(y/1000));c=sum(gone.values())
    if j==X or not c and o is None:return None
    return {"kind":"stale","path":e["path"],"atMs":ms,"at":at(ms),"sender":who,"author":head[1],"authorAt":at(head[0]),"gone":c,"added":c,"base":b,"builtOn":head[2],"sent":s,"urgent":False,"joins":j is not None,"ancestor":A or b,"lines":[l.decode("utf8","replace")[:200] for l in gone][:40]}
def blind(head,e,read=blob,before=None):
    """🙈️ A sending "as new", without a base, over another Mac's text: no receiver can hold it back, since the fifteen-minute rule needs a base. Four of g1-m21 on 1 January 2027, 19:56 to 20:03; one shut every take-over of live as tools. The old sync does so by itself when an unsent own text clashes with an arriving one (`keep_local`, change-sets). Told when NEW lines of the text before, against the one it was built on (`before`), are not in it; all its lines where that is not known."""
    s,who=e.get("sha256"),e["hlc"][21:]
    if e.get("operation")!="put" or e.get("base") or not s or not head or head[1]==who or who=="g1-server" or head[2] in(None,s):return None
    n,x=lines(read(head[2])),lines(read(s))
    if n is None or x is None:return None
    o=lines(read(before)) if before else None;gone=(n-o if o is not None else n)-x;c=sum(gone.values());ms=int(e["hlc"][:13]);at=lambda y:time.strftime("%Y-%m-%d %H:%M:%S",time.localtime(y/1000))
    return {"kind":"stale","blind":True,"path":e["path"],"atMs":ms,"at":at(ms),"sender":who,"author":head[1],"authorAt":at(head[0]),"gone":c,"added":c,"base":None,"builtOn":head[2],"sent":s,"urgent":False,"joins":False,"ancestor":None,"lines":[l.decode("utf8","replace")[:200] for l in gone][:40]} if c else None
def landed(path,ms):
    """🛬️ The landing of ours that wrote this path up to a quarter of an hour before the sending."""
    for x in os.listdir(SHARE):
        if "-rollback-20" not in x:continue
        try:
            j=json.load(open(SHARE+x+"/rollback.json",encoding="utf8"));t=ms/1000-time.mktime(time.strptime(j["at"],"%Y-%m-%d %H:%M:%S"))
            if -5<=t<=900 and path in json.load(open(SHARE+j["stage"]+"/stage.json",encoding="utf8"))["bases"]:return j["stage"]
        except(OSError,ValueError,KeyError):continue
    return None
def absent(r,root=os.path.expanduser("~/Documents/semio/")):
    """🔦️ How many of the lines kept with a finding stand nowhere in that file on live now; -1 when the file is not there."""
    try:have={l.strip().decode("utf8","replace")[:200] for l in open(root+r["path"],"rb").read().split(b"\n")}
    except OSError:return -1
    return sum(l not in have for l in r["lines"])
def refused(r,root=os.path.expanduser("~/Documents/semio/"),read=blob):
    """🚫️ For a `stale` one: how many lines its sender had added stand nowhere in the file on live, which still holds the newer text. Every Mac refuses such a sending when that text is at least fifteen minutes older (`StaleWriterPolicy`), and nobody tells the sender. 0 when taken, or when nothing of it is missing."""
    try:live=open(root+r["path"],"rb").read()
    except OSError:return 0
    a,b,c=lines(read(r["sent"])),lines(read(r["base"])),lines(live)
    return 0 if r.get("kind")!="stale" or None in(a,b,c) or hashlib.sha256(live).hexdigest()==r["sent"] else sum(((a-b)-c).values())
def big_lock(e,size=lambda s:os.path.getsize(f"{STORE}blobs/{s[:2]}/{s}")):
    """🔒️ A lock above 1 MB, which Cargo writes anew and nobody reads line by line; every other large file is looked at, since just those cannot be secured on the Macs (`taxonomy.json`, 1 January 2027, 20:03: not rung at the old limit of 1 MB)."""
    try:return e["path"].endswith("Cargo.lock") and bool(e.get("sha256")) and size(e["sha256"])>1<<20
    except OSError:return True
class Run:
    """🔁️ Keeps where each journal was read to, the texts of the last two days per path, and of everything older only short sums: which path had which text, and who sent its newest when."""
    def __init__(self,days=14):self.at,self.last,self.had,self.newest,self.names,self.parents,self.days={},collections.defaultdict(list),set(),{},[],collections.defaultdict(dict),days
    def keep(self,e):
        """🧺️ Notes one sending in the short sums; the newest by time, in whatever order the journals are read."""
        ms,who=int(e["hlc"][:13]),e["hlc"][21:]
        if who not in self.names:self.names.append(who)
        if e.get("sha256"):self.had.add(hash((e["path"],e["sha256"])))
        k=hash(e["path"]);v=ms<<8|self.names.index(who)
        if v>=self.newest.get(k,(0,0))[0]:self.newest[k]=(v,e.get("sha256"))
    def head(self,path):
        v=self.newest.get(hash(path));return (v[0]>>8,self.names[v[0]&255],v[1]) if v else None
    def events(self):
        out=[];now=time.time();edge=(now-86400*self.days)*1000;near=(now-86400*2)*1000
        for f in glob.glob(STORE+"origins/*/segments/[0-9]*.jsonl"):
            try:
                z=os.path.getsize(f);a=self.at.get(f,0)
                if z<=a or f not in self.at and os.path.getmtime(f)*1000<edge:continue
                with open(f,"rb") as h:
                    h.seek(a)
                    for l in h:
                        if not l.endswith(b"\n"):break
                        a+=len(l)
                        try:e=json.loads(l)
                        except ValueError:continue
                        if not e.get("path") or not e.get("hlc") or e["path"].startswith(".🧬semio"):continue
                        ms=int(e["hlc"][:13])
                        if ms>=near:out.append({k:e.get(k) for k in("path","hlc","sha256","base","operation")})
                        elif ms>=edge:self.keep(e)
                self.at[f]=a
            except OSError:continue
        return sorted(out,key=lambda e:e["hlc"])
    def look(self,since):
        """🔎️ The findings among what is new, sent at or after `since` (ms)."""
        found=[]
        for e in self.events():
            V,W=self.last[e["path"]],self.parents[e["path"]];(W.setdefault(e["sha256"],e["base"]) if e["sha256"] and e["base"] and e["base"]!=e["sha256"] else None);r=(blind(self.head(e["path"]),e,before=W.get((self.head(e["path"]) or (0,0,None))[2])) or stale(self.head(e["path"]),e,parents=W) or again(self.head(e["path"]),hash((e["path"],e["sha256"])) in self.had,e) or judge(V,e) or turns(V,e)) if int(e["hlc"][:13])>=since and not big_lock(e) else None
            if r and not(r["sender"]=="g1-server" and landed(r["path"],r["atMs"])):found.append({**r,"missingOnLive":absent(r),"refusedLines":refused(r)})
            V.append((int(e["hlc"][:13]),e["sha256"],e["hlc"][21:]));del V[:-12];self.keep(e)
        return found
def test():
    T={"o":b"\n".join(b"old line %d"%i for i in range(10)),"x":b"bin\0"};T["b"]=T["o"]+b"\n"+b"\n".join(b"their line %d"%i for i in range(10));T["n"]=T["o"]+b"\nmine 1\nmine 2";T["k"]=T["b"]+b"\nmine 1"
    h=lambda ms,m:f"{ms:013d}-000000-{m}";V=[(1000,"o","g1-m07"),(2000,"b","g1-m16")];e=lambda s,m="g1-m07",ms=3000,b="b":{"path":"p","hlc":h(ms,m),"sha256":s,"base":b,"operation":"put"};j=lambda x:judge(V,x,T.get)
    assert len(h(1,"g1-m07")[:21])==21 and h(1,"g1-m07")[21:]=="g1-m07"
    r=j(e("n"));assert r["gone"]==10 and r["author"]=="g1-m16" and not r["urgent"] and j(e("o"))["urgent"]
    assert j(e("k")) is None and j(e("n","g1-m16")) is None and j(e("x")) is None and j(e("n",ms=3000+int(WINDOW))) is None and j(e("n",b="z")) is None and j({**e("n"),"operation":"delete"}) is None;a=lambda s,m="g1-m07",known=True,tip="b":again((2000,"g1-m16",tip),known,e(s,m,9*10**9),T.get);assert a("o")["urgent"] and a("o")["gone"]==10 and a("n",known=False) is None and a("b") is None and a("o","g1-m16") is None and a("o",tip="o") is None
    w=lambda s,m="g1-m07",ms=3000,**k:turns([(500,"o","g1-m21"),(1000,k.get("a","k"),"g1-m07"),(2000,"b2","g1-m16")],{**e(s,m,ms),**({"path":k["path"]} if "path" in k else {})},T.get);assert absent({"path":"/none","lines":["a"]},"/none")==-1;T["b2"]=T["k"]+b"\n"+b"\n".join(b"second %d"%i for i in range(9));assert w("k")["gone"]==9 and w("k")["kind"]=="turns" and w("b2") is None and w("k","g1-m16") is None and w("k",ms=3700000) is None and w("k",path="x/Cargo.lock") is None
    T.update(s0=b"a\nlong line b\nc\nd\ne\nf\nlong line g\n",s1=b"a\nlong line b2\nc\nd\ne\nf\nlong line g\n",s2=b"a\nlong line b\nc\nd\ne\nf\nlong line g2\n",s3=b"a\nlong line b3\nc\nd\ne\nf\nlong line g\n");z=lambda s,b="s0",m="g1-m01",tip="s1":stale((9,"g1-m07",tip),e(s,m,50,b),T.get)
    assert join(T["s0"],T["s1"],T["s2"])==b"a\nlong line b2\nc\nd\ne\nf\nlong line g2\n" and z("s2")["joins"] and z("s2")["gone"]==1 and not z("s3")["joins"] and z("s2",b="s1") is None and z("s2",m="g1-m07") is None and z("s1") is None and z("s2",m="g1-server") is None
    q=lambda s,b=None,m="g1-m01",tip="s1":blind((9,"g1-m07",tip),e(s,m,50,b),T.get)
    assert q("s2")["blind"] and q("s2")["gone"]==2 and q("s2",b="s0") is None and q("s1") is None and q("s2",m="g1-m07") is None and q("s2",m="g1-server") is None and blind(None,e("s2","g1-m01",50,None),T.get) is None and refused(q("s2"),"/",T.get)==0 and blind((9,"g1-m07","s1"),e("s2","g1-m01",50,None),T.get,"s0")["gone"]==1
    assert ancestor("m2","n2",{"m2":"m1","m1":"o","n2":"n1","n1":"o"})=="o" and ancestor("a","b",{"a":"x","b":"y"}) is None and ancestor("a","a1",{"a1":"a"})=="a" and ancestor("a","b",{"a":"a0","a0":"a","b":"a0"})=="a0"
    with tempfile.TemporaryDirectory() as d:
        open(d+"/p","wb").write(T["s1"]);r=z("s2");assert refused(r,d+"/",T.get)==1 and refused({**r,"kind":"turns"},d+"/",T.get)==0 and refused({**r,"sent":hashlib.sha256(T["s1"]).hexdigest()},d+"/",lambda s:T.get(s) or T["s1"])==0
    assert big_lock({"path":"a/Cargo.lock","sha256":"x"},lambda s:2<<20) and not big_lock({"path":"a/Cargo.lock","sha256":"x"},lambda s:9) and not big_lock({"path":"a.json","sha256":"x"},lambda s:2<<20)
    R=Run();[R.keep(x) for x in(e("o","g1-m07",5000),e("b","g1-m16",4000))];assert R.head("p")==(5000,"g1-m07","o") and R.head("q") is None and len(R.had)==2;print("all good")
if __name__=="__main__":
    if sys.argv[1:]==["test"]:test()
    else:
        t=time.time();h=float((sys.argv[1:] or ["24"])[0]);R=Run(max(14,h/24+1));F=R.look((time.time()-3600*h)*1000)
        for r in F:print("URGENT" if r["urgent"] else r.get("kind","gather"),r["at"][5:],r["sender"],"over",r["author"],r["authorAt"][11:],f"{r['gone']} of {r['added']}, {r['missingOnLive']} of {len(r['lines'])} missing on live |",r["path"][-90:])
        import resource;print(len(F),"findings |",len(R.last),"paths |",round(time.time()-t,1),"s |",resource.getrusage(resource.RUSAGE_SELF).ru_maxrss>>20,"MB")
