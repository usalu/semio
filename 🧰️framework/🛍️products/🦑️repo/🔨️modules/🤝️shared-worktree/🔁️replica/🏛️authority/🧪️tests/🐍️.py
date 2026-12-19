"""🏛️ Independent oracle of the authority republish verdict: plays the language-agnostic fixture with the standard library only (`check`, prints every mismatch, exit 1 on one) or writes it (`generate`).
@see ./🧫️fixtures/🔣️.json
@see ../🧬️schema/🔣️.json
"""
import itertools,json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
FIXTURE_FILE=os.path.join(HERE,"🧫️fixtures","🔣️.json")
POLICY=json.load(open(os.path.join(HERE,"..","🧬️schema","🔣️.json"),encoding="utf-8"))["definitions"]["Policy"]["const"]
A="a"*64;B="b"*64;C="c"*64
GOOD="🧰️framework/🔨️x/🟦️.ts"

def excluded(path):
    if not isinstance(path,str) or path=="" or path.startswith("/") or "\0" in path or "\\" in path: return True
    if any(p in ("","..",".") for p in path.split("/")): return True
    return any(path.startswith(x) for x in POLICY["excludedPrefixes"])

def verdict(c):
    if excluded(c["path"]): return "excluded"
    if c["base"]==c["sha256"]: return "same-base"
    if c["file"] is None: return "gone"
    if c["file"]=="other": return "not-file"
    if c["file"]!=c["sha256"]: return "moved"
    if c["head"]!=c["sha256"]: return "unregistered"
    return "republish"

def base(**kw):
    c={"path":GOOD,"sha256":A,"base":B,"file":A,"head":A}
    c.update(kw);return c

def cases():
    out=[base(),base(base=A),base(file=None),base(file="other"),base(file=B),base(file=C),base(head=None),base(head=B),base(head=C)]
    for path in [".git/index",".git/objects/aa/bb","a/.git/x",".cache/f/held-stale.jsonl",".cache/f/authority/x.batch","../x","a/../x","/etc/x","a//b","","a/.","a\\b","Cargo.lock","a/b/Cargo.lock",".cache/x","a/.cache/f/x"]: out.append(base(path=path))
    for ordered in itertools.product([A,B,C],[A,B,None,"other"],[A,B,C,None],["a/b.ts",".git/HEAD"]):
        out.append(base(sha256=ordered[0],file=ordered[1],head=ordered[2],path=ordered[3]))
    return out

def generate():
    rows=[]
    for c in cases():
        row=dict(c);row["expected"]=verdict(c);rows.append(row)
    with open(FIXTURE_FILE,"w",encoding="utf-8") as handle: json.dump({"version":1,"cases":rows},handle,ensure_ascii=False,indent=1);handle.write("\n")
    print(f"wrote {len(rows)} cases")

def check():
    data=json.load(open(FIXTURE_FILE,encoding="utf-8"));bad=0
    for index,c in enumerate(data["cases"]):
        got=verdict(c)
        if got!=c["expected"]: bad+=1;print(f"case {index}: expected {c['expected']} got {got}")
    print(f"{len(data['cases'])} cases, {bad} mismatches")
    return 1 if bad else 0

if __name__=="__main__":
    if len(sys.argv)>1 and sys.argv[1]=="generate": generate()
    else: sys.exit(check())
