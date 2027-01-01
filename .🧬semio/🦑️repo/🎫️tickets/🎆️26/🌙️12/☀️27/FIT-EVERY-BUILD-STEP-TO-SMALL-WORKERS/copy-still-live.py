#!/usr/bin/env python3
"""🧊️ After a light run: names every file the tests load, and what lies beside the tests, apart from the stage's own, whose text on live changed since the copy was laid. Exit 1: one the tests load for certain (list `.sure` beside the list), one beside a test file they load for certain (the test files of the run are among these), or one in a module of the stage; others, reached only through an import a run may never take or by name, and what lies beside those, are named and leave exit 0 (1 January 2027: two renderer files beside a test that was only named had voided a green run of 219 cases, while that test itself did not count). Without the `.sure` list every loaded file counts. Usage: copy-still-live.py <stage folder> <copy> <seconds since 1970 at which laying began> <list of the loaded files, from leaves-the-copy.py with LOADED_LIST>"""
import filecmp,os,sys
stage,copy,since=sys.argv[1],sys.argv[2],float(sys.argv[3]);live=os.path.expanduser("~/Documents/semio");mine={os.path.relpath(os.path.join(a,f),stage+"/tree") for a,_,fs in os.walk(stage+"/tree") for f in fs};seen=0;moved=[]
loaded={l.rstrip("\n") for l in open(sys.argv[4],encoding="utf8")};beside=set()
for r in loaded:
    d=os.path.dirname(r)
    if "🧪️tests" in d:beside|={d+"/"+n for n in (os.listdir(copy+"/"+d) if os.path.isdir(copy+"/"+d) else [])}
firm=None
if os.path.isfile(sys.argv[4]+".sure"):firm={l.rstrip("\n") for l in open(sys.argv[4]+".sure",encoding="utf8")}
homes={r.split("/🧪️tests/")[0] if "/🧪️tests/" in r else os.path.dirname(r) for r in mine};homes={h+"/" for h in homes if h.count("/")>=3}
near={os.path.dirname(r) for r in firm if "🧪️tests" in os.path.dirname(r)} if firm else set()
def counts(r):return not firm or r in firm or os.path.dirname(r) in near or any(r.startswith(h) for h in homes)
for r in sorted(loaded|beside):
    p=os.path.join(copy,r);q=os.path.join(live,r)
    if r in mine or not os.path.isfile(p):continue
    seen+=1
    if not os.path.isfile(q):moved.append(r+" (gone from live)") if r in loaded else None
    elif os.stat(q).st_ctime>=since and not filecmp.cmp(p,q,shallow=False):moved.append(r)
if not loaded:print("[live] no list of loaded files");sys.exit(1)
hard=[m for m in moved if counts(m.removesuffix(" (gone from live)"))];soft=[m for m in moved if m not in hard]
print(f"[live] {seen} files compared, {len(firm) if firm else seen} loaded for certain; {len(hard)} that count changed on live since the copy was laid",*(m[-80:] for m in hard[:3]))
if soft:print(f"[live] {len(soft)} others changed, reached only by name or a late import, not counted:",*(m[-80:] for m in soft[:8]))
sys.exit(1 if hard else 0)
