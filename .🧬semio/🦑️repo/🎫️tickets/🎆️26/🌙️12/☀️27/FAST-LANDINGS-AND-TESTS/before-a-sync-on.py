#!/usr/bin/env python3
"""🔌️ before-a-sync-on.py <mac>… | joined <mac> <path end> "<who joined it, where>" | test: before the sync of a resting Mac is switched on. Names every text of its own that one of our landings went past while it was off (`resting-own-texts.jsonl`, written by own-texts.py): as soon as its sync runs, live's text arrives there, and on a Mac that only receives it replaces the own one whole. Each is asked of the Mac now: settled when the Mac has live's text by now, or when somebody has written down that it is joined. Exit 0: nothing open; 1: open texts, named; 2: the Mac does not answer, so nothing is known. It knows only what our landings met, not everything unsent there: for that ask worker-readiness' list as well.
@see own-texts.py, still-off.py"""
import hashlib,json,os,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));F=T+"/resting-own-texts.jsonl";L=os.path.expanduser("~/Documents/semio/")
def judge(rows,now,live):
    """⚖️ now: path to the Mac's sum, None without the file, missing key without an answer. Gives the open rows and those not known."""
    open_,dark=[],[]
    for r in {(r["path"]):r for r in rows if not r.get("joined")}.values():
        p=r["path"]
        if p not in now:dark.append(p)
        elif now[p] is not None and now[p]!=live(p):open_.append((p,now[p]))
    return sorted(open_),sorted(dark)
def rows(mac):return [r for r in map(json.loads,filter(str.strip,open(F,encoding="utf8"))) if r["machine"]==mac]
def ask(mac,paths):
    out={}
    for i in range(0,len(paths),40):
        try:
            t=subprocess.run(["repo","fleet","mesh","call",mac,"read","--input=-","--json","--language=en"],input=json.dumps({"paths":paths[i:i+40]},ensure_ascii=False).encode(),capture_output=True,timeout=90,cwd=L).stdout.decode()
            for x in json.JSONDecoder().raw_decode(t[t.find("{"):])[0]["result"]["rows"]:
                if x.get("sha256") or x.get("error")=="missing":out[x["path"]]=x.get("sha256")
        except Exception:pass
    return out
def sha(p):
    try:return hashlib.sha256(open(L+p,"rb").read()).hexdigest()
    except OSError:return None
def main(mac):
    mac=mac if mac.startswith("g1-") else "g1-"+mac;r=rows(mac);paths=sorted({x["path"] for x in r if not x.get("joined")});o,d=judge(r,ask(mac,paths) if paths else {},sha)
    print(f"{mac}: {len(paths)} paths met by our landings while it was off | OPEN, to be joined first: {len(o)} | not known: {len(d)} | {time.strftime('%d %b %T')}")
    for p,h in o:print("  JOIN FIRST",h[:12],p)
    for p in d[:10]:print("  not known",p)
    return 1 if o else 2 if d else 0
def joined(mac,end,who):
    a=[json.loads(l) for l in open(F,encoding="utf8") if l.strip()];n=0
    for r in a:
        if r["machine"]==mac and r["path"].endswith(end):r["joined"]=who;n+=1
    open(F+".n","w",encoding="utf8").write("".join(json.dumps(r,ensure_ascii=False)+"\n" for r in a));os.replace(F+".n",F);print(n,"written down");return 0 if n else 1
def test():
    r=[{"path":"a"},{"path":"b"},{"path":"c"},{"path":"d","joined":"x"},{"path":"e"}];live={"a":"1","b":"2","c":"3","e":None}.get
    assert judge(r,{"a":"1","b":"9","e":None},live)==([("b","9")],["c"]) and judge([],{},live)==([],[]);print("all good")
if __name__=="__main__":
    a=sys.argv[1:];sys.exit(test() if a==["test"] else joined(*a[1:]) if a[:1]==["joined"] and len(a)==4 else max(main(m) for m in a) if a else __doc__)
