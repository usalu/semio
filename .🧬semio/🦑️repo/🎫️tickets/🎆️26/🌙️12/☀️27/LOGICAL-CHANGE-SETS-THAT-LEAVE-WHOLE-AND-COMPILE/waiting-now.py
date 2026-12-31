#!/usr/bin/env python3
"""⏳️ What a Mac's sync copies to the store again in every round, and what relief would take off: from the machine's copy database (`slow-copy.py` first), the times of its blobs (a round renews the time of every waiting file) and the journals. Writes ~/.local/share/semio/<m>-waiting-now.json and prints the groups A to E. Reads only; asks no machine.
Usage: nice -n 19 python3 -I waiting-now.py <m18> [minutes a blob time may lie back=35]"""
import collections,glob,json,os,re,sqlite3,subprocess,sys,time,zlib
m=sys.argv[1];window=float(sys.argv[2]) if len(sys.argv)>2 else 35
L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";S="/Users/Shared/semio-store/v1/";now=time.time()
d=sqlite3.connect("file:"+L+m+"-unsent.sqlite?mode=ro",uri=True,timeout=60)
rows={p:(s,t,b) for p,s,t,b in d.execute("select path,sha256,mtime_ms,bytes from files") if "⚡️cache" not in p and not p.startswith(".git/")}
def copied(sha):
    try:return os.stat(f"{S}blobs/{sha[:2]}/{sha}").st_mtime
    except OSError:return None
times={p:copied(v[0]) for p,v in rows.items()}
SINCE=time.mktime(time.strptime("2026-12-31 17:00","%Y-%m-%d %H:%M"))
def excluded(p,size):return "🗑️generated" in p or p.endswith((".log",".out")) or size>1048576 or bool(re.search(r"(^|/)(\.env[^/]*|id_(rsa|ed25519|ecdsa)|credentials[^/]*)$|\.(pem|key|p12|pfx|jks)$",p))
candidates={p:v for p,v in rows.items() if not excluded(p,v[2]) and (times[p] is not None and now-times[p]<=window*60 or times[p] is None and now-v[1]/1000<=window*60)}
own=set();heads={}
def journal(files,wanted):
    for f in files:
        if "/._" in f:continue
        for l in open(f,encoding="utf8",errors="replace"):
            i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
            if p not in wanted:continue
            h=l.find('"hlc":"');j=l.find('"sha256":"');yield p,l[h+7:h+27],l[j+10:j+74] if j>=0 else None
own={(p,sha) for p,_,sha in journal(glob.glob(f"{S}origins/g1-{m}/segments/*.jsonl"),candidates)}
candidates={p:v for p,v in candidates.items() if (p,v[0]) not in own}
for p,stamp,sha in journal(glob.glob(S+"origins/*/segments/*.jsonl"),candidates):
    if stamp>heads.get(p,("",))[0]:heads[p]=(stamp,sha)
waiting={p:{"path":p,"sha256":sha,"bytes":size,"mtimeMs":when,"copiedAt":None if times[p] is None else int(times[p]*1000),"kind":"changed" if os.path.lexists(R+p) else "new"} for p,(sha,when,size) in candidates.items() if heads.get(p,("",None))[1]!=sha}
print(time.strftime("%T"),m,"waiting",len(waiting),"since 17:00",sum(x["mtimeMs"]/1000>=SINCE for x in waiting.values()),flush=True)
new={p for p,x in waiting.items() if x["kind"]=="new"};changed=set(waiting)-new
def text_of(p):
    row=d.execute("select z from texts where sha256=?",(rows[p][0],)).fetchone()
    return zlib.decompress(row[0]).decode("utf8","replace") if row else ""
NAMING=(".rs",".ts",".tsx",".json",".toml",".mjs",".js",".py")
listed={}
def files_of(folder):
    if folder not in listed:
        try:entries=list(os.scandir(R+folder))
        except OSError:entries=[]
        listed[folder]=([e.name for e in entries if e.is_file(follow_symlinks=False) and e.name.endswith(NAMING) and e.stat().st_size<=600_000],[e.name for e in entries if e.is_dir(follow_symlinks=False) and e.name not in("target","node_modules",".cache",".git","🗑️generated")])
    return listed[folder]
texts={}
def live(p):
    if p not in texts:texts[p]=open(R+p,encoding="utf8",errors="replace").read()
    return texts[p]
def names(text,at,target):
    if os.path.basename(target) not in text and os.path.basename(os.path.dirname(target)) not in text:return False
    r=os.path.relpath(target,at or ".")
    return any(f"{q}{c}{q}" in text for q in "\"'`" for c in (r,"./"+r))
def around(target):
    parts=target.split("/")[:-1]
    for up in range(len(parts),max(len(parts)-4,0),-1):
        folder="/".join(parts[:up]);here,below=files_of(folder)
        for n in here:yield folder+"/"+n
        for sub in below[:40]:
            for n in files_of(folder+"/"+sub)[0]:yield folder+"/"+sub+"/"+n
named={}
for p in sorted(new):
    for f in around(p):
        if names(live(f),os.path.dirname(f),p):named[p]=f;break
cargo=open(R+"Cargo.toml",encoding="utf8").read();members=re.findall(r'"([^"]+)"',cargo.split("members = [",1)[1].split("\n]",1)[0])
crates=[x for x in members if x+"/Cargo.toml" in new]
def crate_root(x):
    parts=x.split("/")
    return "/".join(parts[:parts.index("📦️packages")]) if "📦️packages" in parts else x
crate={p:x for p in new for x in crates if p.startswith(crate_root(x)+"/") and "🎫️tickets/" not in p}
held={}
mac={p:text_of(p) for p in changed if p.endswith(NAMING)}
for p in sorted(new):
    for c,t in mac.items():
        if names(t,os.path.dirname(c),p):held[p]=c;break
while True:
    more={p:c for p in new if p not in named and p not in crate and p not in held for c in list(held)+list(named)+list(crate) if p.endswith(NAMING) and os.path.dirname(p).startswith(os.path.dirname(c)) and c.endswith(NAMING) and names(text_of(c),os.path.dirname(c),p)}
    if not more:break
    for p,c in more.items():
        if c in held:held[p]=c
        elif c in crate:crate[p]=crate[c]
        else:named[p]=c
for p in new:
    x=waiting[p]
    x["group"],x["by"]=("B",crate[p]) if p in crate else ("A",named[p]) if p in named else ("C",held[p]) if p in held else ("D",None)
for p in changed:
    stamp,sha=heads.get(p,("",None))
    why="no journal ever held the path: it waits for git's answer" if not stamp else "another text is at the head, newer than this file" if int(stamp[:13])>rows[p][1] else "written after the head: waits as a change of an old or unknown base"
    waiting[p]["group"],waiting[p]["by"]="E",why
relief=[p for p in new if waiting[p]["group"] in "ABC"]
past=set()
for i in range(0,len(relief),200):
    g=subprocess.run(["git","--literal-pathspecs","-C",R,"-c","core.quotepath=false","-c","core.fsmonitor=false","log","--all","--no-renames","--format=","--name-only","--",*relief[i:i+200]],capture_output=True,text=True,timeout=900,env={**os.environ,"GIT_OPTIONAL_LOCKS":"0"})
    if g.returncode:print("GIT DID NOT ANSWER: remnants unknown");break
    past|=set(g.stdout.split("\n"))
for p in relief:waiting[p]["gitKnew"]=p in past
json.dump(sorted(waiting.values(),key=lambda x:x["path"]),open(L+m+"-waiting-now.json","w",encoding="utf8"),ensure_ascii=False,indent=0)
g=collections.Counter(x["group"] for x in waiting.values())
print(time.strftime("%T"),m,"waiting",len(waiting),"new",len(new),"changed",len(changed),"| groups",{k:g[k] for k in "ABCDE"},"| not yet copied",sum(x["copiedAt"] is None for x in waiting.values()),"| bytes",sum(x["bytes"] for x in waiting.values()))
print("A to C that git knew and live lacks (removed or renamed remnants, do not bring)",{k:sum(1 for p in relief if waiting[p]["group"]==k and waiting[p]["gitKnew"]) for k in "ABC"})
young=lambda p:time.time()-waiting[p]["mtimeMs"]/1000<1800
def split(p):return "D1" if "🎫️tickets/" in p else "D2" if "🧪️" in p or "🧫️" in p else "D3"
for p in new:
    if waiting[p]["group"]=="D":waiting[p]["class"]=split(p)
json.dump(sorted(waiting.values(),key=lambda x:x["path"]),open(L+m+"-waiting-now.json","w",encoding="utf8"),ensure_ascii=False,indent=0)
for label,keep in (("all waiting",lambda p:True),("written since 17:00",lambda p:waiting[p]["mtimeMs"]/1000>=SINCE)):
    some=[p for p in waiting if keep(p)];tally=collections.Counter(waiting[p].get("class",waiting[p]["group"]) for p in some)
    print(label,len(some),{k:(tally[k],"quiet 30 min",sum(not young(p) for p in some if waiting[p].get("class",waiting[p]["group"])==k)) for k in ("A","B","C","D1","D2","D3","E")})
def kind(p):return "ticket" if "🎫️tickets/" in p else "test" if "🧪️" in p or "🧫️" in p else "note" if p.endswith(".md") else "code or data"
print("D by kind",dict(collections.Counter(kind(p) for p in new if waiting[p]["group"]=="D")))
print("E by reason",dict(collections.Counter(waiting[p]["by"] for p in changed)))
print("ten folders with the most waiting files:")
for folder,n in collections.Counter(os.path.dirname(p) for p in waiting).most_common(10):print(f"  {n:4} {dict(collections.Counter(waiting[p]['group'] for p in waiting if os.path.dirname(p)==folder))} {folder[-120:]}")
for k in "ABC":
    some=[p for p in sorted(new) if waiting[p]["group"]==k]
    print(k,len(some),"folders",[(n,f[-90:]) for f,n in collections.Counter(os.path.dirname(p) for p in some).most_common(6)])
