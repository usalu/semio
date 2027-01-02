"""🔇️ Watches the sync switch of the switched-off Macs, one file, `.cache/f/sync.json`: when it is missing the sync is ON (told by change-sets, 2 January 2027). Every <minutes> it asks each Mac's gate for `log`, which names the file, its size and its text. MISSING: `sync-off` again at once (standing word of the coordinating session, 2 January 2027, about 07:34), proof, RING with the time. Set to on by somebody: no order, RING only. No answer: the last published step of its sync stands in, `sync-paused` is good; no order. Between two rounds the published steps are read every 15 seconds, and a fresh step that only a running sync has (`RUNS`; seen for 70 seconds on twelve switched-off Macs: never) asks that Mac at once. Goes on after a RING. `once` shows the table and gives no order. Usage: switch-guard.py <hours> <minutes> <log> <g1-m01>… | once <g1-m01>…"""
import json,os,signal,subprocess,sys,time
S="/Users/Shared/semio-store/v1/origins/";RUNS={"publish","apply","refresh-read","snapshot-copy","git","hot"}
def ask(m,verb,wait=45):
    p=subprocess.Popen(["repo","fleet","mesh","call",m,verb,"--json"],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True,cwd="/Users/ueli/Documents/semio",env={**os.environ,"SEMIO_LANGUAGE":"en"},start_new_session=True)
    try:q=p.communicate(timeout=wait)[0];return json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0].get("result")
    except ValueError:return None
    except subprocess.TimeoutExpired:os.killpg(p.pid,signal.SIGTERM);p.wait();return None
def verdict(files):
    """⚖️ `off`, `missing`, `on` or `unclear` from the answer of `log`."""
    R=[f for f in files or [] if f.get("name")=="sync.json"]
    if not R:return "unclear"
    if R[0].get("bytes") is None:return "missing"
    t=R[0].get("tail");t="".join(t) if isinstance(t,list) else str(t or "")
    try:return "off" if json.loads(t).get("enabled") is False else "on"
    except ValueError:return "unclear"
def step(m):
    try:a=json.load(open(S+m+"/activity.json"));return a.get("stage"),time.time()-a["wallMs"]/1000
    except (OSError,ValueError,KeyError):return None,None
def look(m):
    r=ask(m,"log");return verdict(r["files"]) if r else "no answer"
def main(a):
    if a[0]=="once":
        for m in a[1:]:s,t=step(m);print(m,look(m),"| step",s,"| age",round(t or 0),"s",flush=True)
        return
    end=time.time()+float(a[0])*3600;wait=float(a[1])*60;log=a[2];M=a[3:];due={m:0 for m in M};said={}
    def say(*x):
        t=" ".join(map(str,(time.strftime("%d. %T"),*x)));print(t,flush=True);open(log,"a",encoding="utf8").write(t+"\n")
    while time.time()<end:
        for m in M:
            s,t=step(m);awake=s in RUNS and t<60
            if not awake and time.time()<due[m]:continue
            due[m]=time.time()+wait;v=look(m)
            if v=="missing":
                say("RING",m,"the switch file is MISSING, the sync was on; step",s);r=ask(m,"sync-off");w=look(m);say("RING",m,"sync-off:",r,"| file now:",w)
            elif v!=said.get(m) or v=="on" or awake:say("RING" if v=="on" or awake else "",m,v,"| step",s,"| age",round(t or 0),"s")
            said[m]=v
            if awake:time.sleep(5)
        time.sleep(15)
if __name__=="__main__":
    assert [verdict(x) for x in([{"name":"sync.json","bytes":None}],[{"name":"sync.json","bytes":9,"tail":['{"enabled":false}']}],[{"name":"sync.json","bytes":9,"tail":'{"enabled":true}'}],[],None)]==["missing","off","on","unclear","unclear"]
    main(sys.argv[1:])
