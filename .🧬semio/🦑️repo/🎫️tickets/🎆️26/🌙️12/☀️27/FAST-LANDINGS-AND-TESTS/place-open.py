#!/usr/bin/env python3
"""🚧️ place-open.py <stage> | test: places where nothing of ours lands for a while, because people are at the same files there and are agreeing who goes on. `closed-places.txt` holds one per line: a part of a path, ` | ` who and why, since when. clear-for-landing.sh asks it, so that no stage gets a GO there by oversight; the left-behind ones neither. A place opens again when its line is taken out, by the word of whoever wrote to the people. For one stage by its full sum it can be open before that: a line `open for <sum> | whose named word, when`, which closes nothing by itself and holds for that sum alone.
@see clear-for-landing.sh"""
import json,os,subprocess,sys,unicodedata
T=os.path.dirname(os.path.abspath(__file__))
def strange(paths):
    """🫥️ Paths with a character nobody sees: a line break, another control character, or a blank at the end of a name (a stage of 1 January 2027, 15:10, with a date behind a line break in four names)."""
    return [p for p in paths if any(unicodedata.category(c)=="Cc" for c in p) or any(s!=s.strip() for s in p.split("/"))]
def shut(paths,lines,own=None):
    """🔎️ The paths of a stage that lie in a closed place, each with the line that closes it; none when a line opens them for its sum."""
    if own and any(l.split(" | ")[0].strip()=="open for "+own and len(l.split(" | "))>1 for l in lines):return []
    L=[l for l in lines if l.strip() and not l.startswith(("#","open for "))];return [(p,l) for p in paths for l in L if l.split(" | ")[0].strip() in p]
def test():
    assert strange(["a/b.rs","a/b.rs\n2027-01-01","a /b","✏️s/🧧️x.ts"])==["a/b.rs\n2027-01-01","a /b"]
    assert shut(["a/🖥️Board/x.ts","b/y.ts"],["# 🖥️Board/ | old","b/ | two people, since 13:37",""])==[("b/y.ts","b/ | two people, since 13:37")];O=["b/ | x","open for abc | the coordinating session, 14:00"];assert shut(["b/y"],O,"abc")==[] and len(shut(["b/y"],O,"abd"))==1 and len(shut(["b/y"],O))==1 and len(shut(["b/y"],["b/ | x","open for abc"],"abc"))==1;print("all good")
if __name__=="__main__":
    if sys.argv[1:]==["test"]:test()
    else:
        own=subprocess.run([sys.executable,"-I",T+"/stage-sum.py",sys.argv[1]],capture_output=True,text=True).stdout.split(" ")[0];ps=json.load(open(os.path.expanduser("~/.local/share/semio/")+sys.argv[1]+"/stage.json",encoding="utf8"))["bases"];odd=strange(ps)
        if odd:print("STRANGE NAME, never to land:",*[repr(p)[-120:] for p in odd[:5]],sep="\n  ");sys.exit(1)
        f=shut(json.load(open(os.path.expanduser("~/.local/share/semio/")+sys.argv[1]+"/stage.json",encoding="utf8"))["bases"],open(T+"/closed-places.txt",encoding="utf8").read().split("\n"),own)
        for p,l in f[:8]:print("CLOSED PLACE:",p[-90:],"|",l)
        print(len(f),"files in a closed place");sys.exit(1 if f else 0)
