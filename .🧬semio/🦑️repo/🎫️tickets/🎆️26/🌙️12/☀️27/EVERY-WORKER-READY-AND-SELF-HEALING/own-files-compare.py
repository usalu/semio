"""⚖️ Compares the walk of one Mac (own-files-walk.py) with live and says which contents exist nowhere on the hub. A file is asked for when live lacks it, when its size differs, or when the sizes are equal but it was written there after <since> and later than live's copy. Names that look like keys, passwords or private data are never read, only counted by folder. Contents up to 1 MiB come through the mesh verb `read`, one question at a time under the same stop rules as the walk; larger ones are only listed (the gate refuses them). Every content is looked for by sum in live, in the store, in the secured texts and by git's own number in git. With --secure the missing ones are written to own-texts-secured/<mac>/<sum> with the path beside it, except those whose text looks like a secret. Nothing is changed on the Mac. --load=4 asks only below that load, otherwise only when its record of waiting requests is older than 5 minutes. --wait=60 is how many minutes it waits for a calm moment. --old="dd.mm.yyyy HH:MM" asks first for the files written before that time. Usage: own-files-compare.py <g1-m11> <free GiB> <since dd.mm.yyyy> [--plan] [--secure]"""
import base64,collections,hashlib,importlib.util as u,json,os,re,subprocess,sys,time
F=[a for a in sys.argv[1:] if a.startswith("--")];A=[a for a in sys.argv[1:] if not a.startswith("--")];m,low=A[0],float(A[1]);since=time.mktime(time.strptime(A[2],"%d.%m.%Y"))*1000
val=lambda n:next((a.split("=",1)[1] for a in F if a.startswith("--"+n+"=")),None);LOAD=float(val("load") or 0);OLD=time.mktime(time.strptime(val("old"),"%d.%m.%Y %H:%M"))*1000 if val("old") else 0;H=os.path.dirname(os.path.abspath(__file__));R="/Users/ueli/Documents/semio/";L=os.path.expanduser("~/.local/share/semio/");B=L+m+"-walk";ST="/Users/Shared/semio-store/v1/";SEC=L+"own-texts-secured/";MIB=2**20
NAME=re.compile(r"(^|/)(\.env(\..*)?|\.npmrc|\.netrc|\.git-credentials|id_(rsa|ed25519|ecdsa|dsa)[^/]*|[^/]*\.(pem|key|p12|pfx|keychain(-db)?|mobileprovision|kdbx|ovpn)|[^/]*(credential|password|passwort|secret)[^/]*\.(json|txt|ya?ml|toml|csv|ini))$",re.I)
TEXT=re.compile(rb"-----BEGIN [A-Z ]*PRIVATE KEY-----|\bsk-ant-[A-Za-z0-9_-]{20,}|\bghp_[A-Za-z0-9]{30,}|\bgithub_pat_[A-Za-z0-9_]{30,}|\bAKIA[0-9A-Z]{16}\b|\bxox[bap]-[0-9A-Za-z-]{20,}")
area=lambda p:"/".join(p.split("/")[:5 if p.startswith("🧰️framework") else 4][:-1]) or "(top)"
def free():
    O=ST+"origins/"+m+"/"
    try:h=json.load(open(O+"host.json"))
    except(OSError,ValueError):return None
    try:w=json.load(open(O+"waiters.json"))
    except(OSError,ValueError):w=dict(atMs=0)
    if LOAD or time.time()-w["atMs"]/1000>=300:w=dict(atMs=h["atMs"],count=0 if h["cpu"]["load"][0]<(LOAD or 4) else -1)
    return h["disk"]["freeBytes"]/2**30>=low and w["count"]==0 and time.time()-min(h["atMs"],w["atMs"])/1000<300
def calm():
    t=time.time()
    while not free():
        if time.time()-t>60*float(val("wait") or 60):print("GAVE UP waiting; start again later");sys.exit(3)
        time.sleep(30)
ask,big,private,same,count=[],[],collections.Counter(),0,0
for l in open(B+".jsonl",encoding="utf8"):
    p,size,ms=json.loads(l);count+=1
    try:s=os.lstat(R+p);live=s.st_size;lm=s.st_mtime*1000
    except OSError:live=None
    kind="new" if live is None else "differs" if live!=size else "same size" if ms>=since and ms>lm+2000 else None
    if kind is None:same+=1;continue
    if NAME.search(p):private[area(p)]+=1;continue
    (big if size>MIB else ask).append((p,size,ms,kind))
q=subprocess.run(["git","--no-optional-locks","-C",R,"check-ignore","--no-index","-z","--stdin"],input="\0".join(x[0] for x in ask+big).encode(),capture_output=True)
if q.returncode not in(0,1):sys.exit("git did not answer: "+q.stderr.decode()[-200:])
ignored=set(q.stdout.decode().split("\0"))-{""};tracked=set(subprocess.run(["git","--no-optional-locks","-C",R,"ls-files","-z"],capture_output=True).stdout.decode().split("\0"));ignored-=tracked;skip=collections.Counter(area(x[0]) for x in ask+big if x[0] in ignored);ask=[x for x in ask if x[0] not in ignored];big=[x for x in big if x[0] not in ignored]
print("left out because git ignores them",sum(skip.values()),dict(skip.most_common(8)),flush=True)
c=lambda X:dict(collections.Counter(x[3] for x in X));print(time.strftime("%T"),"files",count,"| not asked",same,"| to ask",len(ask),c(ask),round(sum(x[1] for x in ask)/MIB),"MiB | over 1 MiB",len(big),c(big),round(sum(x[1] for x in big)/MIB),"MiB | names like keys or private",sum(private.values()),dict(private),flush=True)
if "--plan" in F:
    for k,v in collections.Counter((x[3],area(x[0])) for x in ask).most_common(30):print(v,*k)
    sys.exit()
s=u.spec_from_file_location("r",H+"/../LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/mesh_read.py");M=u.module_from_spec(s);s.loader.exec_module(M)
D=B+"-sums.jsonl";rows={}
if os.path.exists(D):
    for l in open(D,encoding="utf8"):
        x=json.loads(l);rows[x["path"]]=x
os.makedirs(SEC+m,exist_ok=True,mode=0o700);held=collections.defaultdict(list)
for d in os.listdir(SEC):
    if os.path.isdir(SEC+d):
        for n in os.listdir(SEC+d):
            if re.fullmatch(r"[0-9a-f]{64}",n):held[n].append(d)
git=subprocess.Popen(["git","--no-optional-locks","-C",R,"cat-file","--batch-check"],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
def ingit(b):
    git.stdin.write(hashlib.sha1(b"blob %d\0"%len(b)+b).hexdigest().encode()+b"\n");git.stdin.flush();return b" blob " in git.stdout.readline()
ask.sort(key=lambda x:(x[2]>=OLD,{"new":0,"differs":1}.get(x[3],2),x[0]));told=False;todo=[x for x in ask if x[0] not in rows or rows[x[0]]["bytes"]!=x[1] or rows[x[0]].get("where")=="nowhere" and "--secure" in F];last=0;lost=[]
with open(D,"a",encoding="utf8") as out:
    i=0
    while i<len(todo):
        calm();part=[];n=0
        while i<len(todo) and len(part)<150 and n+todo[i][1]<=2.5*MIB:part.append(todo[i]);n+=todo[i][1];i+=1
        if not part:part=[todo[i]];i+=1
        got=M.call(m,[x[0] for x in part],120)
        if set(got)!={x[0] for x in part}:
            more=M.read(m,[x[0] for x in part if x[0] not in got],120,10);got.update(more or {})
        for p,size,ms,kind in part:
            r=got.get(p)
            if r is None or "base64" not in r:lost.append([p,(r or {}).get("error","no answer")]);continue
            b=base64.b64decode(r["base64"]);h=hashlib.sha256(b).hexdigest()
            if h!=r["sha256"]:lost.append([p,"sum wrong"]);continue
            try:now=hashlib.sha256(open(R+p,"rb").read()).hexdigest()
            except OSError:now=None
            where="live" if now==h else "store" if os.path.exists(ST+"blobs/"+h[:2]+"/"+h) else "secured" if h in held else "git" if ingit(b) else "nowhere";x={"path":p,"sha256":h,"bytes":len(b),"mtimeMs":ms,"kind":kind,"where":where}
            if where=="nowhere":
                if TEXT.search(b):x["where"]="looks like a secret"
                elif "--secure" in F:
                    t=SEC+m+"/"+h;open(t+".new","wb").write(b);os.replace(t+".new",t);open(t+".path","w",encoding="utf8").write(p);held[h].append(m);x["where"]="secured";x["new"]=True
            rows[p]=x;out.write(json.dumps(x,ensure_ascii=False)+"\n")
        out.flush()
        if not told and (i>=len(todo) or (todo[i][2]>=OLD if OLD else todo[i][3]=="same size")):told=True;print(time.strftime("%T"),("OLD FILES DONE" if OLD else "NEW AND DIFFERENT DONE"),dict(collections.Counter(x["where"] for x in rows.values())),"no content",len(lost),lost[:3],flush=True)
        if time.time()-last>120:last=time.time();print(time.strftime("%T"),"asked",i,"of",len(todo),dict(collections.Counter(x["where"] for x in rows.values())),"no content",len(lost),flush=True)
        time.sleep(1)
json.dump({"big":big,"private":private,"lost":lost},open(B+"-rest.json","w"),ensure_ascii=False)
print(time.strftime("%T"),"END",dict(collections.Counter(x["where"] for x in rows.values())),"newly secured",sum(1 for x in rows.values() if x.get("new")),"no content",len(lost),lost[:3])
