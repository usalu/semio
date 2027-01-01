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
def off(m):
    try:return of(subprocess.run(["repo","fleet","mesh","call",m if m.startswith("g1-") else "g1-"+m,"status","--json","--language=en"],capture_output=True,timeout=60,cwd=os.path.expanduser("~/Documents/semio")).stdout.decode(errors="replace"))
    except (OSError,subprocess.SubprocessError):return None
def test():
    w=lambda e:'Run x {y\n'+json.dumps({"ok":True,"result":{"boot":{"facts":{"sync":{"enabled":e}}}}})+"\nend";n=json.dumps({"result":{"boot":{"facts":{"sync":None}}}});assert of(n) is False and of('{"result":{"boot":{"facts":{}}}}') is None and of(w(False)) is True and of(w(True)) is False and of(w("no")) is None and of('{"result":{}}') is None and of("") is None;print("passes")
if __name__=="__main__":test() if sys.argv[1:]==["--test"] else [print(m,{True:"SYNC OFF",False:"sync runs",None:"does not say"}[off(m)]) for m in sys.argv[1:]]
