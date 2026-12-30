"""📥️ After three-counts.py: saves the files of <m>-groups.json that no equal size explains (groups 3, 4b and 4c) into <m>-unsent.sqlite, ignored and private names left out, and tests <n> random files of each equal-size group by checksum (same as a published version or live, or not). Reads the machine only.
Usage: python3 -I copy-named.py <m22> [sample per group=200] [--only-sample]"""
import base64,glob,hashlib,json,os,random,re,sqlite3,sys,time,zlib
os.environ.update(GIT_CONFIG_COUNT="1",GIT_CONFIG_KEY_0="core.fsmonitor",GIT_CONFIG_VALUE_0="false")
m=sys.argv[1];A=[a for a in sys.argv[2:] if a[0]!="-"];N=int(A[0]) if A else 200;L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";ns={};exec(open(L+"mesh_ask.py").read(),ns);exec(open(L+"ignored.py").read(),ns);G=json.load(open(L+m+"-groups.json"));F=json.load(open(L+m+"-full.json"))["files"];say=lambda *a:print(time.strftime("%T"),m,*a,flush=True);sha=lambda b:hashlib.sha256(b).hexdigest()
PRIVATE=re.compile(r"(^|/)(\.env[^/]*|\.npmrc|\.netrc|secrets?|id_(rsa|ed25519|ecdsa)|credentials[^/]*|\.cache|\.git)(/|$)|\.(pem|key|p12|pfx|jks)$|settings\.local\.json$")
db=sqlite3.connect(L+m+"-unsent.sqlite",timeout=300);have={p for p,in db.execute("select path from files")}
def read(paths):
    for i in range(0,len(paths),40):
        rows,left=ns["ask"](m,"read",paths[i:i+40],partly=True);yield rows,left
if "--only-sample" not in sys.argv:
    P=[p for k,v in G.items() if k[:2] in("3 ","4b","4c") for p in v if p not in have and not PRIVATE.search(p)];ig=ns["ignored"](P);big=[p for p in P if F[p][0]>1048576];P=[p for p in P if p not in ig and p not in big];say("to save",len(P),"ignored",len(ig),"over 1 MB",len(big),"MB",sum(F[p][0] for p in P)//1000000);came=new=live=0;lost=[]
    for p in big:db.execute("insert or replace into left_out values(?,?)",(p,"above 1 MB"))
    for rows,left in read(P):
        lost+=left
        for x in rows:
            if "base64" not in x:lost.append(x["path"]);continue
            b=base64.b64decode(x["base64"]);s=sha(b);came+=1
            if s!=x["sha256"]:lost.append(x["path"]);continue
            now=open(R+x["path"],"rb").read() if os.path.isfile(R+x["path"]) else None
            if now==b:live+=1;continue
            db.execute("insert or ignore into texts values(?,?)",(s,zlib.compress(b,6)));db.execute("insert or replace into files values(?,?,?,?,?)",(x["path"],s,len(b),int(x["mtimeMs"]),sha(now) if now is not None else None));new+=1
        db.commit()
    say("END saved",new,"live by now",live,"named but never came",len(lost),lost[:5])
random.seed(time.time());T={k:random.sample(v,min(N,len(v))) for k,v in G.items() if k[:2] in("1 ","2 ","4a")};want={p for v in T.values() for p in v if F[p][0]<=1048576 and not PRIVATE.search(p)};want-=set(ns["ignored"](list(want)));V={p:set() for p in want}
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p in V:
            j=l.find('"sha256":"')
            if j>=0:V[p].add(l[j+10:j+74])
got={};open_=[]
for rows,left in read(sorted(want)):
    open_+=left
    for x in rows:
        if "sha256" in x:got[x["path"]]=(x["sha256"],x.get("base64"),x.get("mtimeMs"))
for k,v in T.items():
    c=[p for p in v if p in got];bad=[p for p in c if got[p][0] not in V[p] and not(os.path.isfile(R+p) and sha(open(R+p,"rb").read())==got[p][0])];say("SAMPLE",k,"compared",len(c),"of",len(v),"| same bytes as published or live",len(c)-len(bad),"| other bytes",len(bad),[p[-70:] for p in bad[:6]])
say("sample without answer",len(open_))
