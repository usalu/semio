"""📦️ Copies named folders of a Mac whole to the hub, read only, through the gate verbs `listing` and `read` (gate 42: parts of files above 1 MiB). Every file is checked by the sum the Mac gives for the WHOLE file; a file that changes meanwhile is read again, three times at most. Can be started again: a file whose size, time and sum are in the list already is passed over. Links, and folders the gate leaves out (`node_modules`, `target`, `.git`, `.cache`), are listed, not copied. Files that look like a key are counted and not kept. Ends at once when the Mac's disk falls below <floor> GiB. Result: `<out>/files/…`, `<out>/list.tsv`, `<out>/left-out.tsv`. Usage: copy-named-folders.py <g1-m14> <out> <floor> <folder> … | test"""
import base64,hashlib,json,os,re,subprocess,sys,tempfile,time
KEY=re.compile(rb"-----BEGIN [A-Z ]*PRIVATE KEY-----|\bsk-ant-[A-Za-z0-9_-]{20,}|\bghp_[A-Za-z0-9]{30,}|\bgithub_pat_|\bAKIA[0-9A-Z]{16}\b");PART=1<<20;MANY=3000000;S="/Users/Shared/semio-store/v1/origins/"
def gate(m,verb,inp):
    for k in range(3):
        try:
            q=subprocess.run(["repo","fleet","mesh","call",m,verb,"--json","--input=-"],input=json.dumps(inp,ensure_ascii=False),capture_output=True,text=True,timeout=180,env={**os.environ,"SEMIO_LANGUAGE":"en"}).stdout;r=json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]
            if r.get("ok"):return r["result"]
        except (ValueError,subprocess.TimeoutExpired):pass
        time.sleep(3)
    raise SystemExit("the gate does not answer "+verb)
def tree(m,roots,ask):
    F=[];left=[];todo=list(roots)
    while todo:
        part,todo=todo[:200],todo[200:];r=ask(m,"listing",{"dirs":part});todo=list(r.get("rest") or [])+todo
        for d in r.get("truncated") or []:left.append((d,"listing cut off"))
        for w in r["rows"]:
            if w.get("error"):left.append((w["dir"],w["error"]));continue
            for n,k,size,at in w["entries"]:
                p=w["dir"]+"/"+n
                if k=="d" and n.lower() in("node_modules","target",".git",".cache"):left.append((p,"folder the gate leaves out"))
                elif k=="d":todo.append(p)
                elif k=="f":F.append((p,size,at))
                else:left.append((p,"link or other"))
    return F,left
def big(m,p,ask):
    for _ in range(3):
        b=bytearray();s=None
        while True:
            x=ask(m,"read",{"paths":[{"path":p,"offset":len(b),"length":PART}]})["rows"][0]
            if x.get("error"):
                if x["error"]=="changed":break
                return None,x["error"]
            if s and x["sha256"]!=s:break
            s=x["sha256"];b+=base64.b64decode(x["base64"])
            if x.get("end"):
                if hashlib.sha256(b).hexdigest()==s:return bytes(b),s
                break
    return None,"keeps changing"
def copy(m,out,roots,ask=gate,room=lambda:None):
    os.makedirs(out,exist_ok=True);L=out+"/list.tsv";had={}
    if os.path.exists(L):
        for l in open(L,encoding="utf8"):c=l.rstrip("\n").split("\t");had[c[0]]=c[1:]
    F,left=tree(m,roots,ask);h=open(L,"a",encoding="utf8");done=0;keys=0
    def keep(p,size,at,b,s):
        nonlocal done,keys
        if KEY.search(b):keys+=1;left.append((p,"looks like a key, not kept"));return
        f=out+"/files/"+p;os.makedirs(os.path.dirname(f),exist_ok=True)
        with open(f+".new","wb") as w:w.write(b)
        os.replace(f+".new",f)
        if hashlib.sha256(open(f,"rb").read()).hexdigest()!=s:raise SystemExit("sum wrong on the hub: "+p)
        h.write(f"{p}\t{size}\t{at}\t{s}\n");h.flush();done+=1
    small=[x for x in F if x[1]<=PART and had.get(x[0],[None,None])[:2]!=[str(x[1]),str(x[2])]];large=[x for x in F if x[1]>PART and had.get(x[0],[None,None])[:2]!=[str(x[1]),str(x[2])]]
    while small:
        room();q=[];n=0
        while small and len(q)<40 and (not q or n+small[0][1]<=MANY):q.append(small.pop(0));n+=q[-1][1]
        r=ask(m,"read",{"paths":[x[0] for x in q]});rows={y["path"]:y for y in r["rows"]}
        for x in q:
            y=rows.get(x[0])
            if y is None:
                if x[0] in (r.get("rest") or []):small.insert(0,x)
                else:left.append((x[0],"no answer"))
            elif y.get("error"):left.append((x[0],y["error"]))
            else:
                b=base64.b64decode(y["base64"])
                if hashlib.sha256(b).hexdigest()!=y["sha256"]:left.append((x[0],"sum wrong on the way"))
                else:keep(x[0],y["bytes"],x[2],b,y["sha256"])
    for p,size,at in large:
        room();b,s=big(m,p,ask)
        if b is None:left.append((p,s))
        else:keep(p,len(b),at,b,s)
    open(out+"/left-out.tsv","w",encoding="utf8").write("".join(f"{a}\t{b}\n" for a,b in left));return len(F),done,len(F)-done-sum(a in {x[0] for x in F} for a,_ in left),left
def test():
    """🧪️ A made-up Mac: small, empty, above 1 MiB, changed once in the middle, a link, a folder left out, a key; then a second start that copies nothing."""
    big1=os.urandom(2*PART+7);T={"r/a.txt":b"a","r/e":b"","r/b.bin":big1,"r/k":b"ghp_"+b"a"*36,"r/s/c":b"c"*900000};D={"r":[["a.txt","f",1,1],["e","f",0,1],["b.bin","f",len(big1),1],["k","f",40,1],["s","d",0,1],["l","l",0,1],["target","d",0,1]],"r/s":[["c","f",900000,1]]};once=[1];calls=[0]
    def ask(m,v,i):
        calls[0]+=1
        if v=="listing":return {"rows":[{"dir":d,"entries":D[d]} for d in i["dirs"]],"rest":[]}
        R=[]
        for p in i["paths"]:
            if isinstance(p,dict):
                if p["offset"]==PART and once[0]:once[0]=0;R.append({"path":p["path"],"error":"changed"});continue
                b=T[p["path"]];c=b[p["offset"]:p["offset"]+p["length"]];R.append({"path":p["path"],"bytes":len(b),"sha256":hashlib.sha256(b).hexdigest(),"base64":base64.b64encode(c).decode(),**({"end":True} if p["offset"]+len(c)==len(b) else {})})
            else:b=T[p];R.append({"path":p,"bytes":len(b),"sha256":hashlib.sha256(b).hexdigest(),"base64":base64.b64encode(b).decode()})
        return {"rows":R,"rest":[]}
    with tempfile.TemporaryDirectory() as t:
        n,done,_,left=copy("x",t,["r"],ask);assert (n,done)==(5,4) and {w for _,w in left}=={"link or other","folder the gate leaves out","looks like a key, not kept"},(n,done,left)
        assert open(t+"/files/r/b.bin","rb").read()==big1 and not os.path.exists(t+"/files/r/k");n,done,_,left=copy("x",t,["r"],ask);assert done==0,done
    print("all good")
if __name__=="__main__":
    if sys.argv[1:]==["test"]:test();sys.exit()
    m,out,floor,roots=sys.argv[1],sys.argv[2],float(sys.argv[3]),sys.argv[4:];t=time.time()
    def room():
        f=json.load(open(S+m+"/host.json"))["disk"]["freeBytes"]/2**30
        if f<floor:raise SystemExit(f"ended: {f:.1f} GiB free on {m}")
    n,done,rest,left=copy(m,out,roots,gate,room);print(time.strftime("%T"),m,"files",n,"| copied now",done,"| there from before",rest,"| left out",len(left),"| minutes",round((time.time()-t)/60));[print("  ",a,b) for a,b in left[:20]]
