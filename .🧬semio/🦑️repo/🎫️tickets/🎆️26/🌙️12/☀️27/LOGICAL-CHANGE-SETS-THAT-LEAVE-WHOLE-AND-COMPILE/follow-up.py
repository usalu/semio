"""👣️ Brings an author's later edits to a new file that the hub had brought in for that author (the machine's own sync has no base for such a file and waits for git). Ticket files only (word of the coordinating session, 31 December), and only when `judge` finds nothing:
 0. the file lies below 🎫️tickets and came in by a landed stage of ticket files; everything else is a kind the coordinating session reads;
 1. live is the hub's newest text of the path, by hash, that text came from this machine in a landed stage, and nobody but the hub published the path since;
 2. the edit is the newest text on the machine, read again right before, and has waited longer than two of its sync rounds (3 minutes at least);
 3. every file it imports is on live already or in the same stage, so a new file is there before or with the edit that names it;
 4. no contract file, Rust, Cargo or other manifest, native input, sync file or tool; not ignored, at most 200 KB, nothing that looks like a secret (vet-held.py's rules, stage-reach.py).
One row per file in follow-up.tsv: time, machine, file, base, new hash, stage; apply-stage.py keeps the old text in the rollback folder.
Usage: python3 -I follow-up.py <m18> [--write] | --test"""
import base64,glob,hashlib,json,os,re,subprocess,sys,time
os.environ.update(GIT_CONFIG_COUNT="1",GIT_CONFIG_KEY_0="core.fsmonitor",GIT_CONFIG_VALUE_0="false")
C=os.path.dirname(os.path.abspath(__file__));L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";O="/Users/Shared/semio-store/v1/origins/";PARENT=os.path.normpath(C+"/../../☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE")+"/";HUB="g1-server";sha=lambda b:hashlib.sha256(b).hexdigest()
CLOSED=re.compile(r"^(?!\.🧬semio/🦑️repo/🎫️tickets/)|\.rs$|\.lock$|(^|/)(Cargo\.toml|package(-lock)?\.json|(📋️)?project\.json|build\.rs)$|(^|/)🦑️repo/(?!🎫️tickets/)|/🏃️process/|shared-worktree|📕️xlsx")
def judge(path,mine,written,live,rows,brought,turn,now,missing,size=0):
    if mine==live:return "live has it"
    if live is None:return "not on live"
    if not rows or rows[-1][3]!=live:return "live is not the newest entry"
    if rows[-1][1]!=HUB:return "somebody else published it last"
    if live not in brought:return "the hub did not bring this text from the author"
    first=next(i for i,r in enumerate(rows) if r[1]==HUB and r[3] in brought)
    if any(r[1]!=HUB for r in rows[first:]):return "somebody else published it since"
    if any(r[3]==mine for r in rows):return "an earlier version"
    if now-written<max(2*turn,180):return "has not waited two rounds"
    if CLOSED.search(path):return "a kind the main session reads"
    if size>200000:return "above 200 KB"
    if missing:return "waits for "+missing[0][-70:]
def test():
    h,a,x="g1-server","g1-m18","g1-m21";row=lambda n,o,s:(str(n),o,"put",s);rows=[row(1,h,"A")];ok=dict(path=".🧬semio/🦑️repo/🎫️tickets/s/a.ts",mine="B",written=0,live="A",rows=rows,brought={"A"},turn=100,now=1000,missing=[]);case=lambda **k:judge(**{**ok,**k})
    assert case() is None;assert case(rows=rows+[row(2,h,"C")],live="C",brought={"A","C"}) is None
    assert case(live="Z")=="live is not the newest entry";assert case(rows=rows+[row(2,x,"D")],live="D")=="somebody else published it last";assert case(rows=rows+[row(2,x,"D"),row(3,h,"A")])=="somebody else published it since";assert case(rows=rows+[row(2,a,"D")],live="D")=="somebody else published it last";assert case(brought={"Q"})=="the hub did not bring this text from the author"
    assert case(now=199)=="has not waited two rounds";assert case(turn=10,now=179)=="has not waited two rounds";assert case(turn=10,now=181) is None;assert case(rows=[row(0,h,"B"),row(1,h,"A")],brought={"A","B"})=="an earlier version"
    assert case(missing=["s/new.ts"])=="waits for s/new.ts"
    for p in("s/a.ts",".🧬semio/🦑️repo/🎫️tickets/s/a.rs","hub/Cargo.toml","a/package.json","bun.lock","p/🦑️repo/🔨️modules/a.ts","f/🏃️process/a.ts","x/🤝️shared-worktree/a.ts"):assert case(path=p)=="a kind the main session reads",p
    assert case(path=".🧬semio/🦑️repo/🎫️tickets/a/b.md") is None;assert case(size=200001)=="above 200 KB";print("21 cases pass")
def brought_by(m):
    B={}
    for d in glob.glob(L+m+"-*-stage-rollback-*"):
        s=d[:d.rindex("-rollback-")]
        if not re.fullmatch(rf"{m}-(held|free-tickets|follow)-\d+-stage",os.path.basename(s)) or not os.path.isfile(s+"/stage.json"):continue
        for p in json.load(open(s+"/stage.json"))["bases"]:
            if os.path.isfile(s+"/tree/"+p):B.setdefault(p,set()).add(sha(open(s+"/tree/"+p,"rb").read()))
    return B
def run(m,write):
    ns={};[exec(open(f,encoding="utf8").read().split("\nif '--test'")[0],ns) for f in(L+"mesh_ask.py",L+"code-stages.py",PARENT+"vet-held.py")];o=json.load(open(O+"g1-"+m+"/activity.json"));turn=o["turnMs"]/1000;B=brought_by(m);P=[p for p in json.load(open(L+m+"-waiting.json"))["edit"] if p in B and os.path.isfile(R+p) and not CLOSED.search(p)];rows={p:[] for p in P}
    if not P:return "none"
    X={x["path"]:x for x in ns["ask"](m,"read",P) if "base64" in x}
    for f in glob.glob(O+"*/segments/*.jsonl"):
        if "/._" in f:continue
        for l in open(f,encoding="utf8",errors="replace"):
            i=l.find('"path":"')
            if l[i+8:l.find('"',i+8)] in rows:e=json.loads(l);rows[e["path"]].append((e["hlc"],f.split("/")[-3],e["operation"],e.get("sha256")))
    T={p:base64.b64decode(x["base64"]) for p,x in X.items() if sha(base64.b64decode(x["base64"]))==x["sha256"]};take={};no={};forms=lambda q:(q,q+".ts",q+".tsx",q+"/index.ts")
    for p,b in T.items():
        live=sha(open(R+p,"rb").read());missing=[q for q in ns["imports"](p,b) if not any(os.path.exists(R+x) for x in forms(q))];w=judge(p,sha(b),X[p]["mtimeMs"]/1000,live,sorted(rows[p]),B[p],turn,time.time(),missing,len(b)) or ("looks like a secret" if ns["SECRET"].search(b) else None)
        if w:no[p]=w
        else:take[p]=(b,live)
    if take and ns["git"](list(take)):return "REFUSED: one of them is ignored by git"
    if not take:return f"none of {len(P)}: "+json.dumps({w:list(no.values()).count(w) for w in set(no.values())},ensure_ascii=False)
    take=dict(sorted(take.items())[:100]);n=max([int(x) for x in re.findall(rf"^{m}-follow-(\d+)-stage","\n".join(os.listdir(L)),re.M)] or [0])+1;N=f"{m}-follow-{n}-stage"
    for p,(b,_) in take.items():q=L+N+"/tree/"+p;os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"wb").write(b)
    json.dump({"version":1,"id":N[:-6],"lane":"agent","title":f"Later edits of g1-{m} to files the hub brought in for it","after":[],"bases":{p:l for p,(_,l) in take.items()},"deletes":[]},open(L+N+"/stage.json","w"),ensure_ascii=False,indent=1)
    go=lambda *a:subprocess.run([sys.executable,"-I",*a],cwd=R,capture_output=True,text=True,timeout=1200);s=go(PARENT+"stage-reach.py",N)
    if s.returncode:return f"{N} FOR THE MAIN SESSION: "+s.stdout.strip()[:300]
    d=go(PARENT+"apply-stage.py",N)
    if d.returncode or "STOP" in d.stdout:return f"{N} FOR THE MAIN SESSION: "+d.stdout.strip()[-300:]
    if not write:return f"{N} would land, {len(take)} files; left out {len(no)}"
    x=go(PARENT+"apply-stage.py",N,"--write");L_=(x.stdout+x.stderr).strip().split("\n");end=("NOT LANDED " if x.returncode else "")+next((l for l in L_ if l.startswith("STOP")),L_[-1])
    if " LIVE True " in end:
        with open(C+"/follow-up.tsv","a",encoding="utf8") as f:[print(time.strftime("%d %H:%M:%S"),m,p,l,sha(b),N,sep="\t",file=f) for p,(b,l) in take.items()]
    return f"{N} {len(take)} files, exit {x.returncode} | {end[:200]} | left out {len(no)}"
if "--test" in sys.argv:test()
elif __name__=="__main__":print(run(sys.argv[1],"--write" in sys.argv))
