#!/usr/bin/env python3
"""🤫️ authors-still.py <stage> [minutes, 15] | test: has nobody sent one of these files for so long, by the journals? The coordinating session's rule for `joined-again-` of 1 January 2027, 14:02: both authors need to be still in the file before a joined text goes over it. What somebody writes and has not sent, own-texts.py sees.
@see join-stale.py, folder-still.py"""
import glob,json,os,sys,time
def last(paths,lines):
    """🕰️ The newest sending of any of these paths: (ms, machine, path), or None."""
    out=None
    for l in lines:
        if not any(p in l for p in paths):continue
        try:e=json.loads(l)
        except ValueError:continue
        if e.get("path") in paths:out=max(out or (0,"",""),(int(e["hlc"][:13]),e["hlc"][21:],e["path"]))
    return out
def test():
    l=lambda ms,p:json.dumps({"hlc":f"{ms:013d}-000000-g1-m07","path":p});assert last({"a/b"},[l(5,"a/b"),l(9,"a/b"),l(20,"a/bc"),"half"])==(9,"g1-m07","a/b") and last({"z"},[l(1,"a")]) is None;print("all good")
if __name__=="__main__":
    if sys.argv[1:]==["test"]:test()
    else:
        ps=set(json.load(open(os.path.expanduser("~/.local/share/semio/")+sys.argv[1]+"/stage.json",encoding="utf8"))["bases"]);m=float((sys.argv[2:] or ["15"])[0]);now=time.time()
        L=(l for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/[0-9]*.jsonl") if now-os.path.getmtime(f)<m*60+60 for l in open(f,encoding="utf8",errors="replace"));x=last(ps,L);ok=not x or now-x[0]/1000>=m*60
        print("still" if ok else "WRITTEN JUST NOW",f"| {x[1]} sent it {(now-x[0]/1000)/60:.0f} minutes ago" if x else f"| no sending seen in the journals written to in the last {m:.0f} minutes");sys.exit(0 if ok else 1)
