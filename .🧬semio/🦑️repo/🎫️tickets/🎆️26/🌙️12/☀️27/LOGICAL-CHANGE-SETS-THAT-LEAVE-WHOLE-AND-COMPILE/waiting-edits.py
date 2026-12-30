"""✍️ The waiting EDITS of a machine against live, reading saved texts only: for each file of <m>-waiting.json the newest published text it could stand on (nearest of the journals' texts), then: same (live has it), over live (base = live), join clean / conflict (git merge-file on copies), or no base. Writes nothing but <m>-edits.json.
Usage: python3 -I waiting-edits.py <m15>"""
import collections,difflib,glob,hashlib,json,os,sqlite3,subprocess,sys,tempfile,time,zlib
m=sys.argv[1];L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";S="/Users/Shared/semio-store/v1/";W=json.load(open(L+m+"-waiting.json"));P=set(W["edit"]);d=sqlite3.connect("file:"+L+m+"-unsent.sqlite?mode=ro",uri=True,timeout=60);sha=lambda b:hashlib.sha256(b).hexdigest();H=collections.defaultdict(list)
for f in glob.glob(S+"origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p in P:
            e=json.loads(l)
            if e.get("operation")=="put":H[p].append((e["hlc"],f.split("/")[-3],e["sha256"]))
def blob(s):
    f=f"{S}blobs/{s[:2]}/{s}"
    try:b=open(f,"rb").read()
    except OSError:return None
    return b if sha(b)==s else None
out=[];print("listed",time.strftime("%H:%M",time.localtime(W["at"])),"edits",len(P))
for p in sorted(P):
    s,t=d.execute("select sha256,mtime_ms from files where path=?",(p,)).fetchone();mine=zlib.decompress(d.execute("select z from texts where sha256=?",(s,)).fetchone()[0]);live=open(R+p,"rb").read() if os.path.isfile(R+p) else None
    if live==mine:k="same";base=None
    elif live is None:k="deleted on live";base=None
    else:
        c=[(difflib.SequenceMatcher(None,x.split(b"\n"),mine.split(b"\n"),autojunk=False).ratio(),h,o,z,x) for h,o,z in {z:(h,o,z) for h,o,z in sorted(H[p])}.values() for x in [blob(z)] if x is not None and len(x)<400000][-40:]
        best=max(c,default=None,key=lambda r:(r[0],r[1]));base=best and best[4]
        if best is None:k="no base"
        elif base==live:k="over live"
        else:
            with tempfile.TemporaryDirectory() as D:
                for n,b in(("m",mine),("b",base),("l",live)):open(D+"/"+n,"wb").write(b)
                r=subprocess.run(["git","merge-file","-p",D+"/l",D+"/b",D+"/m"],capture_output=True);k="join clean" if r.returncode==0 else "conflict"
                if r.returncode==0 and r.stdout==live:k="live has it already"
    last=sorted(H[p])[-1] if H[p] else ("","","");n=difflib.unified_diff((live or b"").decode("utf8","replace").split("\n"),mine.decode("utf8","replace").split("\n"),n=0,lineterm="");x=[l for l in n if l[:1] in "+-" and l[:3] not in("+++","---")]
    out.append({"path":p,"kind":k,"written":t,"sha":s});print(k.ljust(20),time.strftime("%d %H:%M",time.localtime(t/1000)),"| live by",last[1],time.strftime("%d %H:%M",time.localtime(int(last[0][:13])/1000)) if last[0] else "-","| +%d -%d"%(sum(l[0]=="+" for l in x),sum(l[0]=="-" for l in x)),"|",p[-88:])
json.dump(out,open(L+m+"-edits.json","w"),ensure_ascii=False);print(collections.Counter(o["kind"] for o in out))
