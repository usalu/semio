"""🧷️ Secures new files that never left their Mac, from the list of live-is-whole (`{"m21": [[written, bytes, path], …]}`): one Mac at a time in the order given, by the mesh verb `read` (nothing changes there), sums checked, kept as `own-texts-secured/<mac>/<sum>` with path and time beside it. Left out and counted: above 1 MiB, names that look like keys or private data, texts that look like a secret, what git ignores. Not asked: a Mac with a load above 6 a core, below 4 GiB free disk, or with a record older than five minutes. Writes one row per file. Usage: left-behind-secure.py <list.json> <out.tsv> <m21>…"""
import base64,collections,hashlib,json,os,re,subprocess,sys,time
os.nice(max(0,19-os.nice(0)));os.environ["SEMIO_LANGUAGE"]="en";R="/Users/ueli/Documents/semio/";L=json.load(open(sys.argv[1]));out=open(sys.argv[2],"w",encoding="utf8");out.write("mac\tstate\tbytes\twritten\tsum\tpath\n")
NAME=re.compile(r"(^|/)(\.env(\..*)?|\.npmrc|\.netrc|\.git-credentials|id_(rsa|ed25519|ecdsa|dsa)[^/]*|[^/]*\.(pem|key|p12|pfx|keychain(-db)?|mobileprovision|kdbx|ovpn)|[^/]*(credential|password|passwort|secret)[^/]*\.(json|txt|ya?ml|toml|csv|ini))$",re.I);TEXT=re.compile(rb"-----BEGIN [A-Z ]*PRIVATE KEY-----|\bsk-ant-[A-Za-z0-9_-]{20,}|\bghp_[A-Za-z0-9]{30,}|\bgithub_pat_[A-Za-z0-9_]{30,}|\bAKIA[0-9A-Z]{16}\b|\bxox[bap]-[0-9A-Za-z-]{20,}")
def read(m,P):
    for k in range(3):
        try:
            q=subprocess.run(["repo","fleet","mesh","call",m,"read","--json","--input="+json.dumps({"paths":P},ensure_ascii=False)],cwd=R,capture_output=True,timeout=150).stdout.decode();r=json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]["result"];return {y["path"]:y for y in r["rows"]},r.get("rest",[])
        except(ValueError,KeyError,OSError,subprocess.TimeoutExpired):time.sleep(10*(k+1))
    return {},[]
for a in sys.argv[3:]:
    m="g1-"+a;X=L.get(a) or [];c=collections.Counter();h=json.load(open("/Users/Shared/semio-store/v1/origins/"+m+"/host.json"));core=h["cpu"]["load"][0]/(h["cpu"].get("cores") or 10)
    if core>6 or h["disk"]["freeBytes"]<4*2**30 or time.time()-h["atMs"]/1000>300:print(time.strftime("%T"),m,"NOT ASKED: load a core",round(core,1),"free",round(h["disk"]["freeBytes"]/2**30,1),flush=True);continue
    ig=set(subprocess.run(["git","--no-optional-locks","-C",R,"check-ignore","--no-index","-z","--stdin"],input="\0".join(x[2] for x in X).encode(),capture_output=True).stdout.decode().split("\0")) if X else set();D=os.path.expanduser("~/.local/share/semio/own-texts-secured/")+m+"/";os.makedirs(D,exist_ok=True,mode=0o700)
    def row(x,s,k=""):c[s]+=1;out.write("\t".join(map(str,(m,s,x[1],x[0],k,x[2])))+"\n");out.flush()
    todo=[]
    for x in X:
        if NAME.search(x[2]):row(x,"name like a key, not read")
        elif x[2] in ig:row(x,"ignored by git, not read")
        elif x[1]>1<<20:row(x,"above 1 MiB")
        else:todo.append(x)
    by={x[2]:x for x in todo};P=[x[2] for x in todo]
    while P:
        g=[];n=0
        while P and len(g)<30 and n+by[P[0]][1]<=2500000:n+=by[P[0]][1];g.append(P.pop(0))
        got,rest=read(m,g)
        for p in g:
            y=got.get(p)
            if y is None:row(by[p],"no answer");continue
            if "base64" not in y:row(by[p],"gone there by now" if y.get("error")=="missing" else "refused: "+str(y.get("error"))[:50]);continue
            b=base64.b64decode(y["base64"]);k=hashlib.sha256(b).hexdigest()
            if k!=y["sha256"]:row(by[p],"sum wrong");continue
            if TEXT.search(b):row(by[p],"looks like a secret, not kept");continue
            if os.path.isfile(R+p) and open(R+p,"rb").read()==b:row(by[p],"on live by now");continue
            if os.path.exists(D+k):row(by[p],"secured before",k);continue
            open(D+k+".new","wb").write(b);os.replace(D+k+".new",D+k);open(D+k+".path","w",encoding="utf8").write(p+"\n"+by[p][0]+"\n");row(by[p],"secured",k)
        time.sleep(3)
    print(time.strftime("%T"),m,"listed",len(X),dict(c),flush=True)
print("END",flush=True)
