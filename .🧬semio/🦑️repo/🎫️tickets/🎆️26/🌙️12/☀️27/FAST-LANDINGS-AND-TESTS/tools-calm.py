#!/usr/bin/env python3
"""🍃️ tools-calm.py [minutes, 15] | test: has nobody sent anything into the build tools' code for so long? `calm` for the door's third step and its real calls afterwards means these two places, `📚️library/🏗️build` and `🏃️process`; what others send elsewhere does not matter (coordinating session, 1 January 2027, 14:07). By the journals: a slow Mac's sending counts when it arrives here, not when it was written. Says who sent last what; exit 0 when calm.
@see authors-still.py, clear-for-landing.sh"""
import glob,json,os,sys,time
PLACES=("🦑️repo/🔨️modules/📚️library/🏗️build/","🧰️framework/🔨️modules/🏃️process/")
def last(lines,ours=lambda p,ms:False):
    """🕰️ The newest sending into one of the places: (ms, machine, path), or None. `ours`: whether a sending of the hub is a landing of ours, which is no person at work."""
    out=None
    for l in lines:
        if not any(p in l for p in PLACES):continue
        try:e=json.loads(l)
        except ValueError:continue
        p=e.get("path") or ""
        if any(x in p for x in PLACES) and not p.startswith(".🧬semio") and not(e["hlc"][21:]=="g1-server" and ours(p,int(e["hlc"][:13]))):out=max(out or (0,"",""),(int(e["hlc"][:13]),e["hlc"][21:],p))
    return out
def unchanged(path,ms,root=os.path.expanduser("~/Documents/semio/")):
    """🔁️ A sending of the hub whose file there was last written more than ten minutes before: the healer asks for it again, nobody works on it."""
    try:return ms/1000-os.path.getmtime(root+path)>600
    except OSError:return False
def test():
    l=lambda ms,p:json.dumps({"hlc":f"{ms:013d}-000000-g1-m07","path":p},ensure_ascii=False);a="x/🦑️repo/🔨️modules/📚️library/🏗️build/a.ts";assert last([l(5,a),l(9,"🧰️framework/🔨️modules/🖱️ui/b.ts"),l(8,".🧬semio/"+a)])==(5,"g1-m07",a) and last([]) is None and last([json.dumps({"hlc":"0000000000007-000000-g1-server","path":a},ensure_ascii=False)],lambda p,ms:True) is None;import tempfile
    with tempfile.TemporaryDirectory() as d:open(d+"/a","w").close();m=os.path.getmtime(d+"/a")*1000;assert unchanged("a",m+700_000,d+"/") and not unchanged("a",m+5_000,d+"/") and not unchanged("b",m,d+"/")
    print("all good")
if __name__=="__main__":
    if sys.argv[1:]==["test"]:test()
    else:
        m=float((sys.argv[1:] or ["15"])[0]);now=time.time();import importlib.util;s=importlib.util.spec_from_file_location("o",os.path.dirname(os.path.abspath(__file__))+"/older-base.py");o=importlib.util.module_from_spec(s);s.loader.exec_module(o);x=last((l for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/[0-9]*.jsonl") if now-os.path.getmtime(f)<m*60+3600 for l in open(f,encoding="utf8",errors="replace")),lambda p,ms:unchanged(p,ms) or o.landed(p,ms));g=now-x[0]/1000 if x else 1e9;print(("CALM" if g>=m*60 else "NOT CALM")+(f" | {x[1]} {g/60:.0f} minutes ago: {x[2][-90:]}" if x else " | nothing in the last hour"));sys.exit(0 if g>=m*60 else 1)
