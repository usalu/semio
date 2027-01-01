#!/usr/bin/env python3
"""🔔️ live-can-be-promoted.py [hours] | test: says at once when live can no longer be taken over as the repo tools of a machine, because somebody sent half of a set (a name its hand-over file does not name: `stageEntryCustodyV1`, 1 January 2027, 08:00, found by chance at 08:22). Two ways. The bell: every 30 s the small record `promotion-failure.json` of each running machine; a refusal for lack of memory or time is none of ours, nor one that is older than another machine's later take-over, nor one because the tree changed while it was read (1 January 2027, 13:17: two old refusals rang although g1-m07 and g1-m14 had taken over since). The round: after a quarter of an hour without a change of a tool file, if one has changed since the last good run, the hub is calm (hub-calm.py) and no other heavy turn runs, a real would-promote over live. Ends with exit 1 and the reason at the first finding, once per cause; then somebody writes the entry for the author and lays the mend. Writes only its own small state.
@see promote-together.sh, hub-calm.py"""
import glob,hashlib,json,os,re,shutil,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));KEPT=os.path.expanduser("~/.local/share/semio/fast-landings");L=os.path.expanduser("~/Documents/semio/");S=os.path.expanduser("~/.local/share/semio/");R="/Users/Shared/semio-store/v1/origins/";STATE=KEPT+"/live-can-be-promoted.json"
ALL=["g1-server"]+["g1-m%02d"%n for n in(1,7,10,14,15,16,18,21)];C=L+".🧬semio/🦑️repo/⚡️cache/implementation/"
def cause(lines):
    """🔎️ The line that names a fault of the code, or None: memory, waiting and ended runs are not one."""
    for l in lines:
        if re.search(r"has no export|half written|Cannot find module|Could not resolve|SyntaxError|tree is not promoted:",l) and not re.search(r"warden|not enough free|waiting \d+s|captured tree is incomplete or changed",l):return re.sub(r"\s+"," ",l)[:420]
    return None
def stale(failed,taken):
    """🕰️ Whether a refusal is overtaken: some machine has taken over live after it."""
    return any(x>=failed for x in taken)
def rings(first,seen,now):
    """🔕️ first: cause to (when first seen, its machines); seen: cause to machines now. A cause rings when two machines have it or one keeps it for five minutes: a file that is just being exchanged while somebody works on it is no fault (g1-m18, 1 January 2027, 10:02)."""
    for c in list(first):
        if c not in seen:del first[c]
    for c,m in seen.items():first.setdefault(c,(now,set()))[1].update(m)
    return [c for c,(at,m) in first.items() if len(m)>1 or now-at>=300]
def tools():
    """🧰️ Path and time of every file the packed tools hold, as it stands on live; the newest change."""
    seen=set()
    for x in glob.glob(C+"*/current.json"):
        try:seen|={r["path"] for r in json.load(open(os.path.dirname(x)+"/"+json.load(open(x))["digest"]+".json",encoding="utf8"))["files"]}
        except(OSError,ValueError,KeyError):pass
    times=[(os.path.getmtime(L+p),p) for p in seen if os.path.isfile(L+p)];return max(times) if times else (0,"")
def due(newest,good,now,calm,busy):
    """⏱️ Whether a real run is wanted: something newer than the last good one, a quarter of an hour of rest, a calm hub, nobody else's turn."""
    return newest>good and now-newest>=900 and not busy and calm()
def run():
    """🧪️ One would-promote over live as it is: a stage with one tool file in live's own text, so that all entries are captured."""
    p="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/⌨️command/🟦️.ts";n="live-as-it-is-CHECK-ONLY-stage";os.makedirs(os.path.dirname(S+n+"/tree/"+p),exist_ok=True);shutil.copyfile(L+p,S+n+"/tree/"+p)
    json.dump({"version":1,"id":n[:-6],"lane":"agent","title":"Live as it is: can it be promoted?","after":[],"deletes":[],"bases":{p:hashlib.sha256(open(L+p,"rb").read()).hexdigest()}},open(S+n+"/stage.json","w",encoding="utf8"),ensure_ascii=False)
    began=time.time();r=subprocess.run(["/usr/bin/nice","-n","19","/bin/zsh",T+"/promote-chain.sh",n],capture_output=True,text=True,env={**os.environ,"AFTER":"1"});log=sorted(glob.glob(T+"/🗑️generated/promote-together-*.log"),key=os.path.getmtime)[-1]
    t=open(log,encoding="utf8",errors="replace").read();return ("promotable" in t and "REFUSED" not in t),cause(t.split("\n")) or r.stdout.strip()[-300:],time.time()-began
def main(hours):
    import importlib.util
    try:st=json.load(open(STATE,encoding="utf8"))
    except(OSError,ValueError):st={"good":time.time(),"told":[],"seconds":[]}
    save=lambda:json.dump(st,open(STATE,"w",encoding="utf8"),ensure_ascii=False);calm=lambda:subprocess.run([sys.executable,"-I",T+"/hub-calm.py"],capture_output=True).returncode==0;end=time.time()+3600*hours;look=0;newest=(0,"");first={}
    while time.time()<end:
        seen={};taken=[]
        for m in ALL:
            try:taken.append(json.load(open(R+m+"/promoted.json",encoding="utf8"))["promotedAtMs"])
            except(OSError,ValueError,KeyError):pass
        for m in ALL:
            try:d=json.load(open(R+m+"/promotion-failure.json",encoding="utf8"))
            except(OSError,ValueError):continue
            c=None if stale(d.get("updatedMs") or 0,taken) else cause([str(x) for x in d.get("lines",[])])
            if c and c not in st["told"]:seen.setdefault(c,set()).add(m)
        for c in rings(first,seen,time.time()):st["told"]=(st["told"]+[c])[-200:];save();print(time.strftime("%T"),"REFUSED on",*sorted(first[c][1]),"|",c);return 1
        if time.time()-look>300:newest=tools();look=time.time()
        if due(newest[0],st["good"],time.time(),calm,os.path.exists(S+"light-turns/another-heavy-turn") or os.path.exists(S+"light-turns/quiet")):
            at=time.time();ok,why,took=run();st["seconds"].append(round(took));save();print(time.strftime("%T"),"would-promote over live:","promotable" if ok else "NOT: "+why,f"| {took:.0f} s",flush=True)
            if not ok:return 1
            st["good"]=at;save()
        time.sleep(30)
    print(time.strftime("%T"),"over; runs so far and their seconds:",st["seconds"]);return 0
def test():
    assert cause(["[capacity] waiting 89s for command: not enough free","x.ts: [implementation] The module a has no export `b` that this file imports"]).startswith("x.ts") and cause(["[warden] command waits: host memory is critical","[capacity] waiting 3s"]) is None and cause([]) is None
    assert cause(["[implementation] Promoting the live tree to a sealed snapshot of x.","[implementation] The live tree is not promoted: a/b.ts:7:1 The module c has no export `d`","[implementation] Not promoted: the candidate is blocked"]).startswith("[implementation] The live tree is not promoted")
    y=lambda:True;assert due(100,50,1000,y,False) and not due(40,50,1000,y,False) and not due(200,50,1000,y,False) and not due(100,50,1000,y,True) and not due(100,50,1000,lambda:False,False);f={};assert rings(f,{"x":{"a"}},0)==[] and rings(f,{"x":{"a"}},299)==[] and rings(f,{"x":{"a"}},300)==["x"] and rings(f,{},301)==[] and rings(f,{"x":{"a"}},302)==[] and rings(f,{"x":{"b"}},303)==["x"];assert stale(5,[1,6]) and not stale(5,[1,4]) and not stale(5,[]) and cause(["[implementation] The live tree is not promoted: (capture):0:0 Exact source cannot be promoted because the captured tree is incomplete or changed."]) is None;print("all good")
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["test"] else main(float((sys.argv[1:] or ["10"])[0])))
