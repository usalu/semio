"""🛎️ Says when a workspace of live stops or begins to load: after every new manifest in the journals, and after the hub's list changes, asks Cargo (without --locked, no compiler) for the hub, drawing, and the nearest workspaces above the arrived manifests, at most four of those a round. A failure counts only if it is still there 60 seconds later. Ends at the first workspace that stops loading; one that did not load at the start is only named. Reads only. Usage, from the checkout root: python3 -I load-bell.py [hours, 10]"""
import glob,json,os,re,subprocess,sys,time
A="/private/tmp/claude-501/s/660433929186/scratchpad/ask.py";O="/Users/Shared/semio-store/v1/origins/";ALWAYS=["🌎️hub","✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing"];pos={f:os.path.getsize(f) for f in glob.glob(O+"*/segments/*.jsonl")}
def ask(w):
    o=subprocess.run(["nice","-n","19",sys.executable,"-I",A,"empty-CHECK-ONLY-stage",w],env={**os.environ,"ASK_KEEP":"union-bell"},capture_output=True,text=True).stdout;return (None,"") if " fits " in o else (o.split("error:",1)[1].strip()[:300],o) if "error:" in o else ("NOT KNOWN",o)
def arrived():
    s=set()
    for f in glob.glob(O+"*/segments/*.jsonl"):
        n=os.path.getsize(f);k=pos.get(f,0)
        if n<=k:continue
        b=open(f,"rb");b.seek(k);t=b.read();e=t.rfind(b"\n")+1;pos[f]=k+e
        s|={r["path"] for r in map(json.loads,t[:e].decode("utf8","replace").split("\n")[:-1]) if r.get("path","").endswith("Cargo.toml") and "🎫️tickets" not in r["path"]}
    return s
def above(p):
    d=os.path.dirname(p)
    while d:
        f=d+"/Cargo.toml"
        if os.path.isfile(f) and re.search(r"^\[workspace\]",open(f,encoding="utf8").read(),re.M):return d
        d=os.path.dirname(d)
known=sys.argv[2:];wrong=[w for w in known if not os.path.isfile(w+"/Cargo.toml")]
if wrong:sys.exit("no such workspace: "+", ".join(wrong))
ALWAYS+=[w for w in known if w not in ALWAYS];bad={w:e for w in ALWAYS for e in [ask(w)[0]] if e};print(time.strftime("%T"),"watching; not loading now:",bad or "nothing",flush=True);end=time.time()+3600*float(sys.argv[1] if len(sys.argv)>1 else 10)
while time.time()<end:
    time.sleep(60);new=arrived()
    if not new:continue
    W=ALWAYS+[w for w in sorted({above(p) for p in new}-{None}) if w not in ALWAYS][:4]
    for w in W:
        e=ask(w)[0]
        if e=="NOT KNOWN":continue
        if e and w not in bad:
            time.sleep(60);e=ask(w)[0]
            if e and e!="NOT KNOWN":print(time.strftime("%T"),"STOPPED LOADING:",w,"|",e,"| arrived:",*sorted(new)[:6],sep="\n  ");sys.exit()
        elif not e and bad.pop(w,None):print(time.strftime("%T"),"LOADS AGAIN:",w,flush=True)
