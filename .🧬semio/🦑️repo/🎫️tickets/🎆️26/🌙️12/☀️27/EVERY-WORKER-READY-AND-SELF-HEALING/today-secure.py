"""🌅️ Secures what the author of one Mac wrote since <dd.mm.yyyy HH:MM>: lists the folders of its known unsent texts and the folders below the named areas (verb `listing`), and reads every file written since then that differs from live (verb `read`, up to 1 MiB; nothing changes there). Skips caches, generated output and names that look like keys. Usage: today-secure.py <g1-m17> <since> <area>…"""
import base64,collections,hashlib,json,os,re,subprocess,sys,time
R="/Users/ueli/Documents/semio/";L=os.path.expanduser("~/.local/share/semio/");os.environ["SEMIO_LANGUAGE"]="en";m=sys.argv[1];since=time.mktime(time.strptime(sys.argv[2],"%d.%m.%Y %H:%M"))*1000;AREA=sys.argv[3:];SKIP={".git",".cache","node_modules","target","🗑️generated","dist"};CACHE=".🧬semio/🦑️repo/⚡️cache";KEY=re.compile(r"(^|/)(\.env|\.npmrc|\.netrc|id_rsa|id_ed25519)|\.(pem|key|p12|pfx|kdbx)$|(credential|password|secret)[^/]*\.(json|txt|ya?ml|toml|ini)$",re.I)
def call(verb,inp):
    for k in range(3):
        try:
            q=subprocess.run(["repo","fleet","mesh","call",m,verb,"--json","--input="+json.dumps(inp,ensure_ascii=False)],cwd=R,capture_output=True,timeout=150).stdout.decode();return json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]["result"]
        except(ValueError,KeyError,OSError,subprocess.TimeoutExpired)as e:print(time.strftime("%T"),verb,"no answer",type(e).__name__,flush=True);time.sleep(8*(k+1))
    return {}
known={os.path.dirname(l.split("\t")[0]) for l in open(L+"own-unsent-texts/"+m+".tsv",encoding="utf8",errors="replace")};known={d for d in known if not d.startswith(CACHE)};todo=sorted(known|set(AREA));seen=set(todo);new=[];c=collections.Counter()
while todo:
    part=todo[:200];r=call("listing",{"dirs":part});rest=r.get("rest",[]) if r else [];add=[]
    for x in r.get("rows",[]):
        for n,k,size,ms in x.get("entries",[]):
            p=(x["dir"]+"/" if x["dir"] else "")+n
            if k=="d" and n not in SKIP and p not in seen and any(p.startswith(a+"/") for a in AREA):seen.add(p);add.append(p)
            elif k=="f" and ms>=since:new.append((p,size,ms))
    c["folders"]+=len(part)-len(rest);todo=(rest if len(rest)<len(part) else [])+add+todo[200:];time.sleep(1)
print(time.strftime("%T"),dict(c),"written since then",len(new),flush=True);D=L+"own-texts-secured/"+m+"/";new=sorted(set(new));read=[x for x in new if x[1]<=1<<20 and not KEY.search(x[0])]
for p,size,ms in new:
    if size>1<<20:print("too large",size,p)
    elif KEY.search(p):c["name like a key, not read"]+=1
while read:
    g=[];n=0
    while read and len(g)<30 and n+read[0][1]<=2500000:n+=read[0][1];g.append(read.pop(0))
    got={y.get("path"):y for y in call("read",{"paths":[x[0] for x in g]}).get("rows",[])}
    for p,size,ms in g:
        y=got.get(p) or {}
        if "base64" not in y:c["refused"]+=1;print("refused",p,y.get("error","no answer"));continue
        b=base64.b64decode(y["base64"]);k=hashlib.sha256(b).hexdigest()
        if os.path.isfile(R+p) and open(R+p,"rb").read()==b:c["same as live"]+=1;continue
        if os.path.exists(D+k):c["already secured"]+=1
        else:
            open(D+k+".new","wb").write(b);os.replace(D+k+".new",D+k);open(D+k+".path","w",encoding="utf8").write(p+"\n"+time.strftime("%d.%m.%Y %T",time.localtime(ms/1000))+"\n");c["newly secured"]+=1
        print(time.strftime("%T",time.localtime(ms/1000)),k[:12],"new file" if not os.path.isfile(R+p) else "differs",p)
    time.sleep(1)
print(time.strftime("%T"),"END",dict(c),flush=True)
