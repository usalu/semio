"""🎫️ Of <m>-waiting.json the new ticket files as one stage `<m>-held-<n>-stage` for the main session: not ignored, not known or deleted elsewhere (once.py), no log or build output, no key, whole path short enough, not younger than 3 minutes, not in an earlier stage that has not landed. At most 100 files a stage; files of tickets that several machines write to (land-rule.py) stand in stages of their own. Usage: python3 -I waiting-tickets.py <m18>"""
import collections,glob,json,os,re,shutil,sqlite3,sys,time,zlib
os.environ.update(GIT_CONFIG_COUNT="1",GIT_CONFIG_KEY_0="core.fsmonitor",GIT_CONFIG_VALUE_0="false")
m=sys.argv[1];L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";d=sqlite3.connect("file:"+L+m+"-unsent.sqlite?mode=ro",uri=True,timeout=60);P=[p for p in json.load(open(L+m+"-waiting.json"))["new"] if "🎫️tickets/" in p];row={p:(s,t) for p,s,t in d.execute("select path,sha256,mtime_ms from files")};ns={};exec(open(L+"ignored.py").read(),ns);exec(open(L+"once.py").read(),ns);ig=ns["ignored"](P);on=ns["once_live"](P)
S=re.compile(rb"PRIVATE KEY-----|sk-ant-|gh[pousr]_[A-Za-z0-9]{30}|AKIA[0-9A-Z]{16}|xox[bpars]-[0-9]");c=collections.Counter();X={};wait={p for f in glob.glob(L+m+"-held-*-stage/stage.json") if not glob.glob(os.path.dirname(f)+"-rollback-*") for p in json.load(open(f))["bases"]}
for p in P:
    s,t=row[p];b=zlib.decompress(d.execute("select z from texts where sha256=?",(s,)).fetchone()[0]);w="ignored by git" if p in ig else "known elsewhere" if p in on else "log or output" if re.search(r"\.(log|jsonl|pyc|tmp)$|🗑️generated|/dist/",p) else "looks like a key" if S.search(b) else "path too long" if len(R+p)>256 else "waits in an earlier stage" if p in wait else "too young" if t/1000>time.time()-180 else "on live by now" if os.path.lexists(R+p) else ""
    if w:c[w]+=1
    else:X[p]=b
n=max([int(re.search(rf"/{m}-held-(\d+)-",x)[1]) for x in glob.glob(L+m+"-held-*") if re.search(rf"/{m}-held-\d+-",x)] or [0]);rule={};exec(open(os.path.dirname(os.path.abspath(__file__))+"/land-rule.py",encoding="utf8").read().split('\nif "--test"')[0],rule);both=rule["shared"]() if X else set();sides=[[p for p in sorted(X) if rule["ticket"](p) in both],[p for p in sorted(X) if rule["ticket"](p) not in both]];names=[]
for part in [s[i:i+100] for s in sides for i in range(0,len(s),100)]:
    n+=1;D=f"{L}{m}-held-{n}-stage/";names.append(f"{m}-held-{n}-stage")
    for p in part:q=D+"tree/"+p;os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"wb").write(X[p])
    json.dump({"version":1,"id":f"{m}-held-{n}","lane":"agent","title":f"New ticket files waiting on g1-{m}","after":[],"bases":{p:None for p in part},"deletes":[]},open(D+"stage.json","w"),ensure_ascii=False,indent=1)
print(m,"waiting tickets",len(P),"| STAGE",", ".join(names) or "none",len(X),"files",sum(map(len,X.values()))//1024,"KB | left out",dict(c),"| tickets",collections.Counter(p.split("/")[6] for p in X).most_common(4))
