import json,sys,mmap,glob,re,os,hashlib,urllib.parse,collections
R="/Users/ueli/Documents/semio"; store="/Volumes/semio-store/v1"
S="🎓️teaching/🏛️architecture/🧍️staffage/"
TK=".🧬semio/🦑️repo/🎫️tickets/🎆️26/"
def inscope(p):
    if p.startswith(S): return True
    if p.startswith(TK):
        a=p.split('/')
        return len(a)>=6 and 'STAFFAGE' in a[5] if len(a)>5 else False
    return False
snap=sorted(glob.glob(store+"/snapshots/g1-server/*.json"))[-1]
SF=open(snap,'rb'); mm=mmap.mmap(SF.fileno(),0,access=mmap.ACCESS_READ)
pre=[re.escape(S.encode()),re.escape(urllib.parse.quote(TK,safe="/-_.~").encode()),re.escape(TK.encode())]
rx=re.compile(rb'"((?:'+b'|'.join(pre)+rb')(?:[^"\\]|\\.)*)":\{"hlc":"([^"]+)","operation":"(\w+)"(?:,"sha256":"([0-9a-f]+)")?')
head={}
for m in rx.finditer(mm):
    p=urllib.parse.unquote(m.group(1).decode()); 
    if inscope(p): head[p]=(int(m.group(2).split(b'-')[0]),m.group(2).decode(),m.group(3).decode(),(m.group(4) or b'').decode(),'snapshot')
n=0
for sf in glob.glob(store+"/origins/*/segments/*.jsonl"):
    for l in open(sf,errors="replace"):
        if '"operation"' not in l: continue
        try:d=json.loads(l)
        except: continue
        p=d.get("path")
        if not p or not inscope(p): continue
        c=(int(d["hlc"].split("-")[0]),d["hlc"],d["operation"],d.get("sha256") or "",sf.split("/")[-3])
        if p not in head or (c[0],c[1])>(head[p][0],head[p][1]): head[p]=c
def sha(p):
    h=hashlib.sha256()
    with open(p,'rb') as f:
        for c in iter(lambda:f.read(1<<20),b''): h.update(c)
    return h.hexdigest()
live={}
for root in [R+"/"+S]+[d for d in glob.glob(R+"/"+TK+"*/*/*") if 'STAFFAGE' in os.path.basename(d)]:
    for dp,dn,fs in os.walk(root):
        dn[:]=[x for x in dn if x!='node_modules']
        for f in fs: live[os.path.relpath(os.path.join(dp,f),R)]=1
out=[]
for p in sorted(set(live)|set(head)):
    h=head.get(p); fp=R+"/"+p
    if h is None or h[2]!="put": continue
    if not os.path.isfile(fp): out.append(dict(path=p,kind="missing-live",head=h)); continue
    st=os.stat(fp)
    if st.st_size==0 and False: pass
    s=sha(fp)
    if s==h[3]: continue
    out.append(dict(path=p,kind="live-older" if st.st_mtime*1000<h[0] else "live-newer",live=s,mtime=st.st_mtime,head=h))
nohead=[p for p in live if p not in head and p.startswith(S)]
print("S live without head",len(nohead),nohead[:5])
json.dump(out,open(sys.argv[1],"w"),ensure_ascii=False)
print(len(head),len(live),collections.Counter(o["kind"] for o in out))
