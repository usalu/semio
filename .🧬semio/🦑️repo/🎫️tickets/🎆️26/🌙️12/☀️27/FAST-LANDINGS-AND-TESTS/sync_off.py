#!/usr/bin/env python3
"""⏻️ sync_off.py <machine>... | --test: whether the sync of a machine is switched off, asked of the machine itself: `fleet mesh call <machine> status`, `result.boot.facts.sync.enabled`. The word `stage` in activity.json does not tell: a switched off sync writes changing words there (worker-readiness, 1 January, 06:17: g1-m08 always `pause`, others `sync-paused` only now and then). The field is empty while the sync runs (g1-m10), only switching off writes into it. True, False, or None when the field is missing or the machine does not answer."""
import json,os,subprocess,sys
def of(answer):
    """🔎️ Reads the field out of the whole output of the call."""
    d=json.JSONDecoder()
    for k,c in enumerate(answer):
        if c!="{":continue
        try:x=d.raw_decode(answer[k:])[0]
        except ValueError:continue
        try:s=x["result"]["boot"]["facts"]["sync"]
        except (KeyError,TypeError):continue
        if s is None:return False
        e=s.get("enabled") if isinstance(s,dict) else None
        return None if not isinstance(e,bool) else not e
    return None
def off(m,limit=60):
    try:return of(subprocess.run(["repo","fleet","mesh","call",m if m.startswith("g1-") else "g1-"+m,"status","--json","--language=en"],capture_output=True,timeout=limit,cwd=os.path.expanduser("~/Documents/semio")).stdout.decode(errors="replace"))
    except (OSError,subprocess.SubprocessError):return None
NOW=os.path.expanduser("~/.local/share/semio/fast-landings/off-now.json")
def settle(says,before,now):
    """🛌️ One Mac's answer and its record: off is off; silence counts as off while its last "off" is younger than 24 hours; "on" never. Gives (whether it rests, the new record). The coordinating session's rule of 2 January 2027, 05:20, for the nine and g1-m21."""
    last=now if says is True else (before or {}).get("off",0);return (True if says is True else False if says is False else True if now-last<86400 else None),{"says":says,"at":now,"off":last}
def rests(names,fresh=150,ask=None):
    """⏱️ Name to whether it rests, all asked at the same time, 30 seconds at most; an answer younger than `fresh` seconds is not asked for again."""
    import concurrent.futures as cf,time
    try:book=json.load(open(NOW,encoding="utf8"))
    except(OSError,ValueError):book={}
    now=time.time();old=[m for m in names if now-book.get(m,{}).get("at",0)>fresh]
    if old:
        with cf.ThreadPoolExecutor(len(old)) as e:got=dict(zip(old,e.map(ask or (lambda m:off(m,30)),old)))
        for m,s in got.items():book[m]=settle(s,book.get(m),time.time())[1]
        open(NOW+f".{os.getpid()}","w",encoding="utf8").write(json.dumps(book,indent=1));os.replace(NOW+f".{os.getpid()}",NOW)
    return {m:settle(book[m]["says"],book[m],now)[0] for m in names}
def test():
    d=86400.0;assert settle(True,None,9*d)==(True,{"says":True,"at":9*d,"off":9*d}) and settle(None,{"off":8.5*d},9*d)[0] is True and settle(None,{"off":7*d},9*d)[0] is None and settle(None,None,9*d)[0] is None and settle(False,{"off":9*d},9*d)==(False,{"says":False,"at":9*d,"off":9*d})
    w=lambda e:'Run x {y\n'+json.dumps({"ok":True,"result":{"boot":{"facts":{"sync":{"enabled":e}}}}})+"\nend";n=json.dumps({"result":{"boot":{"facts":{"sync":None}}}});assert of(n) is False and of('{"result":{"boot":{"facts":{}}}}') is None and of(w(False)) is True and of(w(True)) is False and of(w("no")) is None and of('{"result":{}}') is None and of("") is None;print("passes")
if __name__=="__main__":test() if sys.argv[1:]==["--test"] else [print(m,{True:"SYNC OFF",False:"sync runs",None:"does not say"}[off(m)]) for m in sys.argv[1:]]
