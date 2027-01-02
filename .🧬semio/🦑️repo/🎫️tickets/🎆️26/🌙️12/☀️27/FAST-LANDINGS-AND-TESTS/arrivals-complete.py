#!/usr/bin/env python3
"""📬️ arrivals-complete.py [hours] | test: every five minutes the cheap check of the gate over what has arrived on the hub (left-behind-on-live.py), so that a file that live names and nobody received is known within a quarter of an hour instead of by chance. Keeps `left-behind-now.json`: each missing file with the text and line that name it, the machine that sent that text and since when it is missing; what has come is taken out. Counts in `left-behind-now.tsv`, one row a round. A file missing for less than ten minutes is `young`: somebody may be writing it. Reads journals and live; asks no machine and lands nothing. While the small machines wait more than 450 ms for the store it rests (hub-calm.py over).
@see left-behind-on-live.py"""
import importlib.util,json,os,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));KEPT=os.path.expanduser("~/.local/share/semio/fast-landings");L=os.path.expanduser("~/Documents/semio/");F=KEPT+"/left-behind-now.json"
def merge(old,found,now,exists):
    """🧮️ old and found: path to row. Keeps when each was first missing, drops what is there by now."""
    out={p:r for p,r in old.items() if not exists(p)}
    for p,r in found.items():
        if not exists(p):out[p]={**r,"missingSince":out.get(p,{}).get("missingSince",now),**({"rung":True} if out.get(p,{}).get("rung") else {})}
    return out
def arrived(p,exists=lambda q:os.path.exists(L+q)):
    """📬️ A name without an ending stands for the source file with one (`./alpha-range` is `alpha-range.ts`; live-is-whole, 1 January 2027, 10:57)."""
    return exists(p) or not os.path.splitext(os.path.basename(p))[1] and any(exists(p+e) for e in(".ts",".tsx",".mts",".mjs",".js",".d.ts"))
def shuts(old,rows):
    """🚨️ What shuts a whole workspace for everybody and was not missing in the round before: a list that names a member without its manifest. It rings at once, into left-behind-rings.log, and is not waited for."""
    return [r for p,r in sorted(rows.items()) if r.get("kind")=="member" and p not in old]
def crate(path,exists=lambda q:os.path.exists(L+q)):
    """📦️ The nearest folder above with a manifest of Cargo or a package, else the file's own."""
    d=os.path.dirname(path)
    while d:
        if exists(d+"/Cargo.toml") or exists(d+"/package.json") or exists(d+"/📦️packages/🦀️rust/Cargo.toml"):return d
        d=os.path.dirname(d)
    return os.path.dirname(path)
def absent(rows,now,home=crate):
    """🧩️ Product files that a sent text names and nobody has had for ten minutes and that have not rung yet: (sender, crate) to paths. Tests and their data wait for no one's build."""
    out={}
    for p,r in sorted(rows.items()):
        if now-r["missingSince"]>=600 and not r.get("rung") and p.endswith((".rs",".ts",".tsx",".mjs",".mts")) and not any(x in p+r.get("namedBy","") for x in("🧪️tests","🧫️fixtures",".test.")):out.setdefault((r["sender"],home(p)),[]).append(p)
    return out
def ripe(rows,now):return [p for p,r in rows.items() if now-r["missingSince"]>=600]
def find(since,out):
    r=subprocess.run(["nice","-n","19",sys.executable,"-I",T+"/left-behind-on-live.py",time.strftime("%Y-%m-%d %H:%M",time.localtime(since)),out],capture_output=True,text=True)
    return {x["path"]:x for x in json.load(open(out,encoding="utf8"))} if r.returncode==0 else None
def older(run,since):
    """🧱️ Sendings built on an older text than they say (older-base.py), kept seven days in older-base-now.json; each goes once into the list, with how many of its lines are missing on live. Until 4 January 2027 a list only, no entry to anybody, so that we see how often it is wrong (coordinating session, 1 January 2027, 13:38)."""
    f=KEPT+"/older-base-now.json"
    try:rows=json.load(open(f,encoding="utf8"))
    except(OSError,ValueError):rows=[]
    new=[r for r in run.look(since) if not any((x["path"],x["atMs"])==(r["path"],r["atMs"]) for x in rows)]
    if new:
        json.dump([r for r in rows+new if r["atMs"]/1000>time.time()-7*86400],open(f+".n","w",encoding="utf8"),ensure_ascii=False,indent=1);os.replace(f+".n",f)
        with open(KEPT+"/left-behind-rings.log","a",encoding="utf8") as o:[o.write(f"{time.strftime('%Y-%m-%d %H:%M:%S')} {'STALE BASE, SENT AS NEW WITHOUT A BASE' if r.get('blind') else 'STALE BASE, '+('joins by itself' if r['joins'] else 'collides') if r.get('kind')=='stale' else 'list: an older text word for word' if r['urgent'] else 'list: two in turn, lines dropped' if r.get('kind')=='turns' else 'list: built on an older text'} | {r['sender']} over {r['author']} | {r['gone']} lines, {r['missingOnLive']} of {len(r['lines'])} kept ones missing on live | {r['path']}\n") for r in new if r['missingOnLive']]
def settled(rows,now,judge,absent,wait=600,last=lambda m:0):
    """⏳️ Judges each sending on an older text anew, once, ten minutes after the last text its sender has sent, at the latest thirty after its own: a set comes to live together with its last file (19:30 on 1 January 2027: seven minutes after its first), and 5 of the first 20 rings were wrong. Gives the refused ones, and those that live took after the first look, so that lines of the text before are gone now and its author has not been rung for (live-is-whole, 18:39)."""
    out,over=[],[]
    for r in rows:
        if r.get("judged") or now-max(r["atMs"]/1000,min(last(r.get("sender")),r["atMs"]/1000+1200))<wait or not("refusedLines" in r or r.get("kind")=="stale"):continue
        r["judged"]=True;r["refusedLines"]=judge(r) if r.get("refusedLines") else 0;gone=absent(r)
        if r["refusedLines"]:out.append(r)
        elif gone>0 and not r.get("missingOnLive"):over.append(r)
        r["missingOnLive"]=gone
    return out,over
def since(r,texts):
    """🔂️ Whether the one whose text was replaced has sent the file again since: then they have seen it, and what is out is most likely meant (change-sets, 1 January 2027, 21:06)."""
    return any(m==r.get("author") and at>r["atMs"] and s!=r.get("builtOn") for at,s,m in (texts or {}).get(r["path"],()))
def last_sent(mac,_kept={}):
    """🕰️ When this Mac sent its newest text, from its newest journal piece; asked at most once in 30 seconds."""
    if time.time()-_kept.get(mac,(0,0))[1]<30:return _kept[mac][0]
    import glob as g
    try:f=max(g.glob(f"/Users/Shared/semio-store/v1/origins/{mac}/segments/[0-9]*.jsonl"),key=os.path.getmtime);b=open(f,"rb").read().rstrip().split(b"\n")[-1];at=int(json.loads(b)["hlc"][:13])/1000
    except(OSError,ValueError,KeyError,IndexError):at=0
    _kept[mac]=(at,time.time());return at
def refusals(judge,absent,texts=None):
    f=KEPT+"/older-base-now.json"
    try:rows=json.load(open(f,encoding="utf8"))
    except(OSError,ValueError):return
    before=sum(bool(r.get("judged")) for r in rows);ring,over=settled(rows,time.time(),judge,absent,last=last_sent);over=[r for r in over if not since(r,texts)]
    if sum(bool(r.get("judged")) for r in rows)==before:return
    json.dump(rows,open(f+".n","w",encoding="utf8"),ensure_ascii=False,indent=1);os.replace(f+".n",f);at=time.strftime("%Y-%m-%d %H:%M:%S")
    with open(KEPT+"/left-behind-rings.log","a",encoding="utf8") as o:
        for r in ring:o.write(f"{at} REFUSED BY ALL, TELL THE SENDER | {r['sender']}, sent {r['at'][11:]} | {r['refusedLines']} lines of theirs stand nowhere | {r['author']} had {r['authorAt'][11:]} | {r['path']}\n")
        for r in over:o.write(f"{at} STALE BASE, TAKEN LATE, TELL {r['author']} | {r['sender']} over {r['author']} | {r['missingOnLive']} of {len(r['lines'])} kept lines of {r['author']}'s text of {r['authorAt'][11:]} missing on live | {r['path']}\n")
def modules(at):
    """🧱️ Once an hour: every Rust module file that live names with `#[path]` and that is not there, however old the name (live-is-whole's mods-without-file.py); kept in absent-modules.json, a new one rings. Gives when it looked."""
    if time.time()-at<3600:return at
    import glob as g
    f=g.glob(L+".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️31/LIVE-IS-WHOLE/mods-without-file.py")
    if not f:return time.time()
    r=subprocess.run(["nice","-n","19",sys.executable,"-I","-c","import importlib.util,json,sys;s=importlib.util.spec_from_file_location('m',sys.argv[1]);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);print(json.dumps(sorted(x for d in ('🧰️framework','✏️s','🌎️hub') for x in m.absent(d)),ensure_ascii=False))",f[0]],cwd=L,capture_output=True,text=True,timeout=900);k=KEPT+"/absent-modules.json"
    try:now=[tuple(x) for x in json.loads(r.stdout)]
    except ValueError:return time.time()
    try:old={tuple(x) for x in json.load(open(k,encoding="utf8"))}
    except(OSError,ValueError):old=None
    json.dump(now,open(k+".n","w",encoding="utf8"),ensure_ascii=False,indent=1);os.replace(k+".n",k);new=[x for x in now if old is not None and x not in old]
    with open(KEPT+"/left-behind-rings.log","a",encoding="utf8") as o:[o.write(f"{time.strftime('%Y-%m-%d %H:%M:%S')} ABSENT MODULE, new since the last hour | {q} | named by {p}\n") for q,p in new[:20]]
    return time.time()
def main(hours):
    """⏲️ The look for missing files every five minutes; the look for replaced and refused texts every minute, since on slow Macs a newer text went in 160 of 160 tries and nothing else says so (change-sets, 1 January 2027, 14:34)."""
    spec=importlib.util.spec_from_file_location("older_base",T+"/older-base.py");older_base=importlib.util.module_from_spec(spec);spec.loader.exec_module(older_base);run=older_base.Run();asked=(time.time()-86400)*1000
    there=lambda p:arrived(p);d=T+"/🗑️generated/arrivals";os.makedirs(d,exist_ok=True);end=time.time()+3600*hours
    try:rows=json.load(open(F,encoding="utf8"))["files"]
    except(OSError,ValueError,KeyError):rows={}
    since=time.time()-86400*8 if not rows else time.time()-3600
    looked=0
    while time.time()<end:
        began=time.time();looked=modules(looked)
        if subprocess.run([sys.executable,"-I",T+"/hub-calm.py","over"],capture_output=True).returncode!=0:
            now_ms=time.time()*1000;older(run,asked);refusals(older_base.refused,older_base.absent,run.last);asked=now_ms-900e3
            f=find(since,d+"/found.json")
            if f is not None:
                now=int(time.time());last=rows;rows=merge(rows,f,now,there);old=ripe(rows,now);since=began-900
                with open(KEPT+"/left-behind-rings.log","a",encoding="utf8") as o:[o.write(f"{time.strftime('%Y-%m-%d %H:%M:%S')} SHUTS A WORKSPACE | {r['sender']} | {r['path']} | named by {r['namedBy']}:{r['line']}\n") for r in shuts(last,rows)]
                quiet={p for p,r in rows.items() if now-r["missingSince"]>3600}
                with open(KEPT+"/left-behind-rings.log","a",encoding="utf8") as o:
                    for (m,c),ps in absent(rows,now).items():
                        fresh=[p for p in ps if p not in quiet];[rows[p].update(rung=True) for p in ps]
                        if fresh:o.write(f"{time.strftime('%Y-%m-%d %H:%M:%S')} NAMED AND ABSENT FOR TEN MINUTES | {m} | {len(ps)} product files | {c} | {', '.join(p[len(c)+1:][-70:] for p in ps[:4])}\n")
                if rows!=last or not os.path.exists(F):json.dump({"at":time.strftime("%Y-%m-%d %H:%M:%S"),"files":rows},open(F+".n","w",encoding="utf8"),ensure_ascii=False,indent=1);os.replace(F+".n",F)
                with open(T+"/🗑️generated/left-behind-now.tsv","a") as o:o.write(f"{time.strftime('%Y-%m-%d %H:%M')}\t{len(rows)}\t{len(old)}\t{time.time()-began:.0f}\n")
        while time.time()-began<280:
            time.sleep(55);now_ms=time.time()*1000;older(run,asked);refusals(older_base.refused,older_base.absent,run.last);asked=now_ms-900e3
def test():
    z=[{"atMs":0,"refusedLines":3,"k":5},{"atMs":0,"refusedLines":2,"judged":True},{"atMs":400e3,"refusedLines":1},{"atMs":0,"refusedLines":4,"k":0,"g":7},{"atMs":0,"kind":"stale","g":2,"missingOnLive":2},{"atMs":0,"kind":"turns","g":2},{"atMs":0,"kind":"stale","g":-1}];J=lambda r:r.get("k",9);A=lambda r:r.get("g",0)
    assert since({"path":"p","author":"a","atMs":5,"builtOn":"x"},{"p":[(9,"y","a")]}) and not since({"path":"p","author":"a","atMs":5,"builtOn":"x"},{"p":[(9,"x","a"),(3,"y","a"),(9,"y","b")]}) and not since({"path":"p","author":"a","atMs":5},None)
    assert settled(z,500,J,A,300)==([z[0]],[z[3]]) and z[0]["refusedLines"]==5 and z[3]["refusedLines"]==0 and z[3]["missingOnLive"]==7 and "judged" not in z[2] and "judged" not in z[5] and settled(z,500,J,A,300)==([],[])
    y=lambda:[{"atMs":0,"refusedLines":3,"k":5}];assert settled(y(),700,J,A,last=lambda m:200)==([],[]) and len(settled(y(),801,J,A,last=lambda m:200)[0])==1 and len(settled(y(),1801,J,A,last=lambda m:1795)[0])==1
    q={"c/a.rs":{"sender":"m","missingSince":0,"namedBy":"c/x.rs"},"c/🧪️tests/b.rs":{"sender":"m","missingSince":0},"c/d.rs":{"sender":"m","missingSince":500},"c/e.ts":{"sender":"m","missingSince":0,"rung":True}};assert absent(q,700,lambda p:"c")=={("m","c"):["c/a.rs"]} and crate("a/b/c.rs",lambda x:x=="a/Cargo.toml")=="a" and merge(q,{"c/e.ts":{"sender":"m"}},900,lambda p:False)["c/e.ts"]["rung"]
    r={"a":{"k":1,"missingSince":5},"b":{"k":1,"missingSince":5}};m=merge(r,{"a":{"k":2},"c":{"k":3},"d":{"k":4}},900,lambda p:p in("b","d"));assert m=={"a":{"k":2,"missingSince":5},"c":{"k":3,"missingSince":900}} and ripe(m,1000)==["a"] and ripe(m,1500)==["a","c"];assert [x["path"] for x in shuts({"m":1},{"m":{"path":"m","kind":"member"},"n":{"path":"n","kind":"member"},"o":{"path":"o","kind":"module"}})]==["n"];assert arrived("a/b",lambda q:q=="a/b.ts") and not arrived("a/b.rs",lambda q:q=="a/b.rs.ts") and not arrived("a/b",lambda q:False) and arrived("x.json",lambda q:q=="x.json");print("all good")
if __name__=="__main__":test() if sys.argv[1:]==["test"] else main(float((sys.argv[1:] or ["24"])[0]))
