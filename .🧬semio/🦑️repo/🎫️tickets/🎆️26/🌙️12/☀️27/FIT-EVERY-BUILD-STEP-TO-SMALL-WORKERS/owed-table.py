#!/usr/bin/env python3
"""📋️ Makes the table of a large type check over the scripts landed on one day: file, stage, error, old or ours. "Ours" when the line with the error did not stand in the file before the first landing of the day; "old" when it did, word for word, or when the ledger of live reds knew the same error before; "unclear" when the old text cannot be read or the line only moved among equal ones. A judgement from texts, no proof: an old line can turn red through another file landed today, so "old" is written with "line unchanged".
Usage, from the repository root: owed-table.py <output of the check> <owed-own-files-<day>.tsv> <out.md> | --test"""
import collections,glob,json,os,re,sys,tempfile
ERROR=re.compile(r"^(?P<file>\S.*?\.(?:tsx?|mts|cts))[:(](?P<line>\d+)[:,](?P<column>\d+)\)?:?\s+(?:error\s+)?(?P<code>TS\d+):?\s+(?P<message>.*)$")
def errors(text):
    seen=set();out=[]
    for l in text.split("\n"):
        m=ERROR.match(l.strip())
        if m and (k:=(m["file"],m["line"],m["column"],m["code"])) not in seen: seen.add(k);out.append(m.groupdict())
    return out
def before(path,stages,home):
    """The text of the file before the first landing of the day that touched it: from the rollback folder of the earliest one."""
    found=[]
    for s in stages:
        for d in glob.glob(f"{home}/{s}-rollback-*"):
            record=os.path.join(d,"rollback.json");place=next((p for p in(os.path.join(d,path),os.path.join(d,"tree",path)) if os.path.isfile(p)),None);found.append((os.path.getmtime(d),place,s))
    if not found: return None,None
    _,place,s=min(found);return (open(place,encoding="utf8",errors="replace").read() if place else ""),s
def judge(row,stages,home,root,known):
    if (row["file"],row["code"]) in known: return "old, in the ledger"
    text,_=before(row["file"],stages,home)
    if text is None: return "unclear, no old text"
    try: line=open(os.path.join(root,row["file"]),encoding="utf8",errors="replace").read().split("\n")[int(row["line"])-1].strip()
    except (OSError,IndexError): return "unclear, line not found"
    if text=="": return "ours, new file"
    return "old, line unchanged" if line and line in {l.strip() for l in text.split("\n")} else "ours"
def test():
    with tempfile.TemporaryDirectory() as d:
        os.makedirs(d+"/root/a");os.makedirs(d+"/home/s-stage-rollback-2026-12-30/a");open(d+"/root/a/x.ts","w").write("old line\nnew line\n");open(d+"/home/s-stage-rollback-2026-12-30/a/x.ts","w").write("first\nold line\n")
        rows=errors("typecheck: checking\na/x.ts:1:2: error TS1: one\na/x.ts(2,3): error TS2: two\na/x.ts(2,3): error TS2: two\nnoise");assert [r["code"] for r in rows]==["TS1","TS2"],rows
        say=lambda r,k=set():judge(r,["s-stage"],d+"/home",d+"/root",k);assert say(rows[0])=="old, line unchanged" and say(rows[1])=="ours" and say(rows[1],{("a/x.ts","TS2")})=="old, in the ledger" and judge(rows[0],["gone"],d+"/home",d+"/root",set()).startswith("unclear")
    print("passes")
if __name__=="__main__":
    if sys.argv[1:]==["--test"]: test();sys.exit()
    text=open(sys.argv[1],encoding="utf8",errors="replace").read();owners={l.split("\t")[0]:l.rstrip("\n").split("\t")[1].split(",") for l in open(sys.argv[2],encoding="utf8")};home=os.path.expanduser("~/.local/share/semio");known=set()
    try:
        for r in json.load(open(".cache/f/land-baseline/live-typecheck.json"))["rows"]: known|={(r["file"],x["code"]) for x in r["diagnostics"]}
    except (OSError,KeyError,ValueError): pass
    rows=[(r,owners.get(r["file"],["not in the list"])) for r in errors(text)];judged=[(r,s,judge(r,s,home,".",known)) for r,s in rows];short=lambda p:p.split("/🔨️modules/",1)[-1]
    with open(sys.argv[3],"w",encoding="utf8") as f:
        f.write(f"**Importers still owed: only the {len(owners)} changed scripts themselves were checked.**\n\n| File | Stage | Error | Old or ours |\n|---|---|---|---|\n")
        for r,s,j in sorted(judged,key=lambda x:(not x[2].startswith("ours"),x[1],x[0]["file"],int(x[0]["line"]))): f.write(f"| `{short(r['file'])}:{r['line']}` | {', '.join(x.removesuffix('-stage') if hasattr(x,'removesuffix') else x.replace('-stage','') for x in s)} | {r['code']} {r['message'][:220].replace('|',chr(92)+'|')} | {j} |\n")
    print(len(rows),"errors:",dict(collections.Counter(j for _,_,j in judged)))
