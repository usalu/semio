#!/usr/bin/env python3
"""🎫️ Which new files below the ticket folders of one Mac could live take? Names, sizes and times only, for `late-batch-land.py`, which reads and checks each file itself. Light enough for every half hour: it lists the tickets of the last list, those the Mac's journal named in the last 6 hours and those of the day folders of the last 3 days, and remembers how far it has read the journals.
A candidate was written since 17:00 (the latest 17:00 that has passed), is not on live with that size and no journal knows its path. Rows `{path,bytes,mtimeMs}`, oldest first. Exit 4 when a folder could not be read, and then nothing is written: a partial list is never passed off as whole. Reads only.
Usage: python3 -I tickets-now.py <g1-mNN> <out.json> [--since="dd.mm HH:MM"]"""
import datetime,fcntl,glob,json,os,subprocess,sys,time
import importlib.util as u
begun=time.time();T=os.path.dirname(os.path.abspath(__file__))+"/";L=T.split(".🧬semio/")[0];H=os.path.expanduser("~/.local/share/semio/");O="/Users/Shared/semio-store/v1/origins/"
s=u.spec_from_file_location("m",T+"mesh_read.py");M=u.module_from_spec(s);s.loader.exec_module(M)
A=[a for a in sys.argv[1:] if not a.startswith("--")]
if len(A)!=2:sys.exit(__doc__)
m,out=A;TOP=".🧬semio/🦑️repo/🎫️tickets/";today=datetime.datetime.now()
five=today.replace(hour=17,minute=0,second=0,microsecond=0);five-=datetime.timedelta(days=1) if five>today else datetime.timedelta()
given=next((a[8:] for a in sys.argv if a.startswith("--since=")),None)
since=(datetime.datetime.strptime(f"{today.year}."+given,"%Y.%d.%m %H:%M") if given else five).timestamp()*1000
SKIP={"🗑️generated","target","node_modules",".cache",".git","__pycache__"};NOISE=(".log",".out",".tmp",".lock",".pyc",".pem",".key",".p12",".pfx",".jks")
def left_out(name):return name.endswith(NOISE) or name.startswith((".env","._","id_rsa","id_ed25519","id_ecdsa","credentials")) or name==".DS_Store"

def journals():
    """📒️ Every ticket path a journal knows, and those this Mac wrote in the last 6 hours; only what was appended since the last run is read."""
    cache=H+"tickets-known.json"
    with open(cache+".lock","w") as hold:
        fcntl.flock(hold,fcntl.LOCK_EX)
        try:kept=json.load(open(cache,encoding="utf8"))
        except (OSError,ValueError):kept={"read":{},"known":[]}
        known=set(kept["known"]);read=kept["read"];mark=TOP.encode();recent=set();young=(time.time()-6*3600)*1000;own=f"/{m}/segments/"
        for f in glob.glob(O+"*/segments/*.jsonl"):
            if "/._" in f:continue
            size=os.path.getsize(f);at=read.get(f,0)
            if size<at:at=0
            if size>at:
                with open(f,"rb") as h:
                    h.seek(at)
                    for line in h:
                        if not line.endswith(b"\n"):break
                        at+=len(line);i=line.find(b'"path":"'+mark)
                        if i>=0:known.add(line[i+8:line.find(b'"',i+8)].decode("utf8","replace"))
                read[f]=at
            if own in f and os.path.getmtime(f)*1000>young:
                for line in open(f,"rb"):
                    i=line.find(b'"path":"'+mark);h=line.find(b'"hlc":"')
                    if i>=0 and line[h+7:h+20].isdigit() and int(line[h+7:h+20])>young:recent.add(line[i+8:line.find(b'"',i+8)].decode("utf8","replace"))
        with open(cache+".new","w",encoding="utf8") as h:json.dump({"read":read,"known":sorted(known)},h,ensure_ascii=False)
        os.replace(cache+".new",cache)
    return known,recent

def root(path):
    """🌳️ The ticket folder a path below the tickets lies in: year, month, day and the ticket."""
    parts=path.split("/")
    return "/".join(parts[:7]) if path.startswith(TOP) and len(parts)>7 else None

def paths_of(file):
    try:return [r if isinstance(r,str) else r["path"] for r in json.load(open(file,encoding="utf8"))]
    except (OSError,ValueError,KeyError):return []

known,recent=journals()
starts={root(p) for p in [*recent,*paths_of(H+m.replace("g1-","")+"-waiting-now.json"),*paths_of(out)]}-{None}
days={f"{TOP}🎆️{d:%y}/🌙️{d:%m}/☀️{d:%d}" for d in (today-datetime.timedelta(days=n) for n in range(3))}
calls=0;failed={};todo=sorted(starts|days);seen=set(todo);found={}
def listing(dirs):
    global calls
    calls+=1
    try:
        done=subprocess.run([M.REPO,"fleet","mesh","call",m,"listing","--json","--language=en","--input="+json.dumps({"dirs":dirs},ensure_ascii=False)],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,timeout=60).stdout.decode()
        return json.JSONDecoder().raw_decode(done[done.index('{"'):])[0]["result"]
    except (subprocess.TimeoutExpired,ValueError,KeyError,UnicodeDecodeError):return None
with open(H+"mesh-one-"+m.replace("g1-","")+".lock","w") as one:
    fcntl.flock(one,fcntl.LOCK_EX)
    silent=0
    while todo and silent<2:
        part,todo=todo[:120],todo[120:];answer=listing(part)
        if answer is None:silent+=1;todo=part+todo;continue
        silent=0;rest=[r if isinstance(r,str) else r.get("dir") or r.get("path") for r in answer.get("rest") or []];answered=set(rest)
        for r in answer.get("truncated") or []:failed[r if isinstance(r,str) else str(r)]="truncated"
        for row in answer.get("rows") or []:
            folder=row["dir"];answered.add(folder)
            if row.get("error"):
                if row["error"]!="missing":failed[folder]=str(row["error"])
                continue
            for name,kind,size,when in row.get("entries") or []:
                if "\ufffd" in name:failed[folder]="a name arrived damaged";continue
                p=folder+"/"+name
                if kind=="d":
                    if name not in SKIP and p not in seen:seen.add(p);todo.append(p)
                elif kind=="f" and when>=since and size<=1_000_000 and len(L+p)<=256 and not left_out(name) and p not in known:
                    try:same=os.lstat(L+p).st_size==size
                    except OSError:same=False
                    if not same and root(p):found[p]={"path":p,"bytes":size,"mtimeMs":int(when)}
        for folder in part:
            if folder not in answered:failed[folder]="no answer for it"
        if rest and set(rest)==set(part):
            for folder in rest:failed[folder]="always left for the next call"
        else:todo=rest+todo
for folder in todo:failed.setdefault(folder,"the Mac did not answer")
if failed:
    print(f"{m} NOT WHOLE, nothing written: {len(failed)} folders unread, {int(time.time()-begun)} s, {calls} calls:",*[f"{v}: {k[len(TOP):]}" for k,v in list(failed.items())[:10]],sep="\n  ");sys.exit(4)
rows=sorted(found.values(),key=lambda r:r["mtimeMs"])
with open(out+".new","w",encoding="utf8") as h:json.dump(rows,h,ensure_ascii=False,indent=0)
os.replace(out+".new",out)
print(f"{time.strftime('%T')} {m} {len(rows)} new ticket files, {sum(time.time()-r['mtimeMs']/1000>=1800 for r in rows)} quiet for 30 minutes, {int(time.time()-begun)} s, {calls} calls, {len(seen)} folders")
