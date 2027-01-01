"""🧑‍🔧️ Brings every note "needs a person" of the fleet healers before people: reads only what is new in `v1/fleet/heal/audit/*.jsonl`, and for each Mac and cause it has not met yet makes one entry on the blocker board (English and German) and writes one line NOTE into the log. Looks every two minutes, changes nothing else. The entry is tried again in the next round when the board does not answer; the line comes at once. Usage: person-notes.py <hours> <log> [--audit=<folder>] [--state=<file>] [--board=<program>] [--once]
@see healer-never-resets-stage, `needsPerson` in the healer's `healNoticeV1` rows"""
import glob,json,os,subprocess,sys,time
A=[a for a in sys.argv[1:] if not a.startswith("--")];opt=lambda n,d:next((a.split("=",1)[1] for a in sys.argv if a.startswith("--"+n+"=")),d);end=time.time()+float(A[0])*3600;LOG=A[1]
AUDIT=opt("audit","/Users/Shared/semio-store/v1/fleet/heal/audit");STATE=opt("state",os.path.expanduser("~/.local/share/semio/person-notes.json"));BOARD=opt("board","repo").split(" ");R="/Users/ueli/Documents/semio"
try:S=json.load(open(STATE))
except(OSError,ValueError):S={"read":{},"met":{}}
def save():
    json.dump(S,open(STATE+".new","w"),ensure_ascii=False);os.replace(STATE+".new",STATE)
def say(t):
    line=time.strftime("%d. %T ")+t;open(LOG,"a",encoding="utf8").write(line+"\n");print(line,flush=True)
def new():
    for f in sorted(glob.glob(AUDIT+"/*.jsonl")):
        n=os.path.basename(f)
        if n.startswith("._"):continue
        at=S["read"].get(n,0);size=os.path.getsize(f)
        if size<at:at=0
        with open(f,"rb") as h:
            h.seek(at)
            for l in h:
                if not l.endswith(b"\n"):break
                at+=len(l)
                if b'"needsPerson":true' not in l:continue
                try:x=json.loads(l)
                except ValueError:continue
                if (x.get("detail") or {}).get("needsPerson") is True:yield x
        S["read"][n]=at
def entry(m):
    x=m["notice"];a=["blocker","report","--summary="+x["en"],"--detail=EN: "+x["en"]+" Said by the healer on "+m["healer"]+" at "+time.strftime("%d.%m.%Y %H:%M",time.localtime(m["atMs"]/1000))+". Before anything is restarted or reset there, its unsent files have to be listed and secured.\n\nDE: "+x["de"]+" Gemeldet vom Healer auf "+m["healer"]+". Bevor dort etwas neu gestartet oder zurückgesetzt wird, müssen die nicht gesendeten Dateien aufgelistet und gesichert sein.","--severity=degrading","--category=replica","--suggestion=Look at the machine, secure its unsent files, then decide on the restart or reset by hand","--suggestion-kind=process","--scope=local","--language=en"]
    try:p=subprocess.run(BOARD+a,cwd=R,capture_output=True,timeout=120)
    except(OSError,subprocess.TimeoutExpired)as e:return None,type(e).__name__
    o=(p.stdout+p.stderr).decode(errors="replace").strip();return (o.split("\n")[0][:200] if p.returncode==0 else None),o[-200:]
while True:
    try:
        for x in new():
            k=x["peer"]+"|"+x["notice"]["key"]
            if k in S["met"]:continue
            S["met"][k]={"atMs":x["atMs"],"healer":x["healer"],"notice":{"en":x["notice"]["en"],"de":x["notice"]["de"]},"entry":None};say("NOTE "+x["notice"]["en"])
        save()
        for k,m in S["met"].items():
            if m["entry"] is None:
                m["entry"],why=entry(m);say(f"ENTRY {k} {m['entry']}" if m["entry"] else f"BOARD DID NOT TAKE {k}: {why}");save()
    except OSError as e:say("the store does not answer: "+repr(e)[:160])
    if "--once" in sys.argv or time.time()>=end:break
    time.sleep(120)
