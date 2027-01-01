#!/usr/bin/env python3
"""🧾️ known-on-live.py <stage>: a stage with new files makes the type check reach files live's side of the same check never loads, so live's own errors there look new. Compares every NEW row of the stage's log with the rows other checks of the last six hours found ALSO ON LIVE (same file, line, code and words). A row in a file the stage itself changes never counts as known. Exit 0: all NEW rows are live's own; 1: at least one is not, it is named; 2: no log. | --test"""
import glob,json,os,re,sys,time
H=os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/";S=os.path.expanduser("~/.local/share/semio/")
row=re.compile(r"^(NEW(?! SO FAR )|ALSO ON LIVE) (.+?):(\d+):(\d+) (TS\d+) (.*)$")
def words(w):
    """✂️ The message without the path of a `typeof import(…)`: the compiler cuts that path off at another place in another copy, so the same error read as two (1 January, `🚪️entry.ts:20`, TS2339)."""
    return re.sub(r"typeof import\(.*","typeof import(…)",w)[:120]
def rows(text,kind):return {(m[2],m[3],m[5],words(m[6])) for l in text.split("\n") for m in [row.match(l)] if m and m[1]==kind}
def judge(new,live,mine):return sorted(r for r in new if r[0] in mine or r not in live)
def body(p):return open(p,encoding="utf8",errors="replace").read()
def judged(text):
    """⚖️ Whether the check itself reached a verdict; one cut off for its memory or time leaves no rows, and no rows are no proof."""
    return any(l.startswith("VERDICT ") for l in text.split("\n"))
def main(s):
    n=s.removesuffix("-stage");p=H+f"types7-{n}-stage.log"
    if not os.path.isfile(p):print("no log",p);return 2
    if not judged(body(p)):print("NO VERDICT: the check was cut off or failed, nothing is known");return 2
    live=set()
    for q in glob.glob(H+"types7-*.log"):
        if q!=p and time.time()-os.path.getmtime(q)<21600:live|=rows(body(q),"ALSO ON LIVE")
    new=rows(body(p),"NEW");left=judge(new,live,set(json.load(open(S+(s if os.path.isdir(S+s) else n+"-stage")+"/stage.json",encoding="utf8"))["bases"]))
    for r in left:print("REALLY NEW",r[0][-90:]+":"+r[1],r[2],r[3])
    print(f"JUDGED {'no new error' if not left else str(len(left))+' really new'}: {len(new)-len(left)} of {len(new)} NEW rows are live's own by other checks of today");return 1 if left else 0
def test():
    t="NEW SO FAR a/x.ts:1:2 TS1 no\nNEW a/x.ts:1:2 TS1 words\nALSO ON LIVE b/y.ts:3:4 TS2 other\nNEW b/y.ts:3:4 TS2 other";assert rows(t,"NEW")=={("a/x.ts","1","TS1","words"),("b/y.ts","3","TS2","other")} and rows(t,"ALSO ON LIVE")=={("b/y.ts","3","TS2","other")}
    assert judged("x\nVERDICT no new error: 2") and not judged("[bounded] ENDED: 3075 MB in use") and not judged("")
    u="NEW a/x.ts:1:2 TS1 Property 'q' does not exist on type 'typeof import(\"/p/one/two...'.\nALSO ON LIVE a/x.ts:1:2 TS1 Property 'q' does not exist on type 'typeof import(\"/p/one...'.";assert rows(u,"NEW")==rows(u,"ALSO ON LIVE") and rows(u.replace("'q'","'r'",1),"NEW")!=rows(u,"ALSO ON LIVE"),"only the path may differ"
    n=rows(t,"NEW");o=rows(t,"ALSO ON LIVE");assert judge(n,o,set())==[("a/x.ts","1","TS1","words")] and len(judge(n,o,{"b/y.ts"}))==2;print("passes")
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["--test"] else main(sys.argv[1]) if len(sys.argv)==2 else __doc__)
