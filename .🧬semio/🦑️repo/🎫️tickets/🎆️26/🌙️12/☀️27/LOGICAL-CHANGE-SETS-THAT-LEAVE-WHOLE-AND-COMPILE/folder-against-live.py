"""🗂️ Compares folders of a machine with live by checksum, all levels, and saves every differing text into <m>-unsent.sqlite. Reads the machine only. Usage: python3 -I folder-against-live.py <m20> [--word=<text to mark>] <folder>…"""
import base64,hashlib,json,os,re,sqlite3,sys,time,zlib
os.environ.update(GIT_CONFIG_COUNT="1",GIT_CONFIG_KEY_0="core.fsmonitor",GIT_CONFIG_VALUE_0="false")
m=sys.argv[1];word=next((a[7:].encode() for a in sys.argv if a.startswith("--word=")),None);D=[a.rstrip("/") for a in sys.argv[2:] if not a.startswith("--")];L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";ns={};exec(open(L+"mesh_ask.py").read(),ns);exec(open(L+"ignored.py").read(),ns);sha=lambda b:hashlib.sha256(b).hexdigest();F={};todo=D
while todo:
    rows=ns["ask"](m,"listing",todo);todo=[]
    for r in rows:
        for n,k,s,w in r.get("entries") or []:
            p=r["dir"]+"/"+n
            if k=="d" and n not in("node_modules","dist","📤️dist","🗑️generated","target",".cache"):todo.append(p)
            elif k=="f" and s<=1048576 and not re.search(r"(^|/)\.env|\.(pem|key|p12|pfx)$",p):F[p]=(s,w)
P=[p for p in F if p not in ns["ignored"](list(F))];db=sqlite3.connect(L+m+"-unsent.sqlite",timeout=300);same=0;here=set(P)
for x in ns["ask"](m,"read",P):
    if "base64" not in x:print("not read",x["path"]);continue
    b=base64.b64decode(x["base64"]);p=x["path"];s=sha(b);live=open(R+p,"rb").read() if os.path.isfile(R+p) else None
    if live==b:same+=1;continue
    db.execute("insert or ignore into texts values(?,?)",(s,zlib.compress(b,6)));db.execute("insert or replace into files values(?,?,?,?,?)",(p,s,len(b),int(x["mtimeMs"]),sha(live) if live is not None else None));print("new " if live is None else "edit",time.strftime("%d %H:%M",time.localtime(x["mtimeMs"]/1000)),"*" if word and word in b else " ",p[-120:])
db.commit();gone=[os.path.relpath(r+"/"+f,R) for d in D for r,_,fs in os.walk(R+d) for f in fs];print("same",same,"of",len(P),"| on live, not on",m,len([g for g in gone if g not in F]),[g[-60:] for g in gone if g not in F][:8])
