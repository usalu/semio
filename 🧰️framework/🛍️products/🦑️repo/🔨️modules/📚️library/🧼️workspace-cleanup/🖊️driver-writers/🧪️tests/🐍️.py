"""🐍️ Independent oracle of the driver writers: finds the ticket folders of an invocation with plain path arithmetic (no shared code with the TypeScript module) and prints the mismatches against the folders the fixture expects."""
import json,os,posixpath,sys
here=os.path.dirname(os.path.abspath(__file__))
fx=json.load(open(os.path.join(here,"🧫️fixtures","🔣️.json"),encoding="utf8"))
pol=json.load(open(os.path.join(here,"..","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]["Policy"]["const"]
ROOT="/checkout";prefix=pol["ticketRoot"];depth=pol["ticketDepth"]
def sub(text):return text.replace("{root}",ROOT)
bad=[]
for case in fx["cases"]:
    args=[sub(a) for a in case["args"]];cwd=posixpath.normpath(posixpath.join(ROOT,sub(case["cwd"])))
    cands=[sub(case["environment"].get(n,"")) for n in pol["environment"]]+[cwd]+args+[a.split("=",1)[1] for a in args if a.startswith("--") and "=" in a]
    found=set()
    for cand in cands:
        for base in (cwd,ROOT):
            if cand=="" or "\0" in cand:continue
            absolute=posixpath.normpath(posixpath.join(base,cand))
            rel=posixpath.relpath(absolute,ROOT)
            if rel=="." or rel.startswith(".."):continue
            parts=rel.split("/")
            if len(parts)<len(prefix)+depth or parts[:len(prefix)]!=prefix:continue
            folder="/".join(parts[:len(prefix)+depth])
            if folder in case["tickets"]:found.add(folder)
    if sorted(found)!=case["folders"]:bad.append((case["id"],sorted(found),case["folders"]))
for row in bad:print("MISMATCH",row)
print(len(fx["cases"]),"cases;",len(bad),"mismatches")
sys.exit(1 if bad else 0)
