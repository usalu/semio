"""🐍️ Independent oracle of `repo serve`: replays the journal scenarios with its own small model (first ready address wins, first failure wins, a terminal phase never changes, a running phase whose supervisor is gone or whose heartbeat is older than 8 s is failed as supervisor-lost) and classifies the sample lines with its own regular expressions; prints the mismatches against the expected values of the fixture."""
import json,os,re,sys
here=os.path.dirname(os.path.abspath(__file__))
fx=json.load(open(os.path.join(here,"🧫️fixtures","🔣️.json"),encoding="utf8"))
STALE=8000
ANSI=re.compile(r"\x1b\[[0-9;?]*[ -/]*[@-~]|\x1b\][^\x07]*\x07")
ADDRESS=re.compile(r"https?://(?:127\.0\.0\.1|localhost|0\.0\.0\.0|\[::1\]):[0-9]{2,5}[^\s\"'<>)]*")
FAIL=[re.compile(p,re.I) for p in (r"\berror\b\s*(?:\[|:|TS[0-9]+|E[0-9]{4})",r"\bEADDRINUSE\b",r"\bEACCES\b",r"Cannot find module",r"panicked at",r"\bELIFECYCLE\b",r"\bFATAL\b",r"could not compile")]
bad=[]
for row in fx["lines"]:
    line=ANSI.sub("",row["line"]).replace("\r","").strip()
    found=ADDRESS.search(line)
    if (found.group(0) if found else None)!=row["url"]:bad.append(("url",row["line"]))
    if any(p.search(line) for p in FAIL)!=row["failure"]:bad.append(("failure",row["line"]))
def fold(events,now,beat,alive):
    first=next((e for e in events if e["kind"]=="started"),None)
    phase,url,ff,fail,stop="starting",None,None,None,False
    term=lambda p:p in("failed","stopped")
    for e in events:
        k=e["kind"]
        if k=="output" and phase=="starting":phase="building"
        elif k=="ready" and not term(phase) and phase!="ready":phase="ready";url=e.get("url")
        elif k=="failure-line" and ff is None:ff=e.get("line")
        elif k=="stop-requested":stop=True
        elif k=="failed" and not term(phase):
            phase="failed";fail=e.get("reason","exited")
            if ff is None:ff=e.get("line") or None if e.get("line") else ff
        elif k=="exited" and not term(phase):
            if stop:phase="stopped"
            else:
                phase="failed";fail="exited"
                if ff is None and e.get("line"):ff=e["line"]
    stale=(now-first["atMs"]>STALE) if beat is None else (now-beat>STALE)
    if not term(phase) and (not alive or stale):
        if stop:phase="stopped"
        else:phase="failed";fail="supervisor-lost"
    return phase,url,ff,fail
for s in fx["scenarios"]:
    got=fold(s["events"],s["now"],s["heartbeatAtMs"],s["supervisorAlive"])
    want=(s["expect"]["phase"],s["expect"]["url"],s["expect"]["firstFailure"],s["expect"]["failure"])
    if got!=want:bad.append((s["id"],got,want))
for b in bad:print("MISMATCH",b)
sys.exit(1 if bad else 0)
