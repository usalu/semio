"""H157: the failing lines of one file in an offload JSONL: python3 errs.py <jsonl> <substring> [chars]"""
import json,re,sys
last=None
for l in open(sys.argv[1],encoding="utf8"):
    r=json.loads(l)
    if sys.argv[2] in r["file"] and r["kind"]=="ran": last=r
r=last
if r is None: sys.exit("no run")
t=re.sub(r"/Users/ueli/Documents/semio/\.🧬semio[^ \n\"]*?/proof/","<P>/",r.get("tail",""))
t=t.replace("/Users/ueli/Documents/semio/","<R>/")
out=[ln for ln in t.split("\n") if re.match(r"\s*(error|\(fail\)|Expected|Received|ENOENT|AssertionError|AggregateError|ReferenceError|TypeError)",ln) or "(fail)" in ln or ln.startswith("error")]
print(r["status"],r.get("pass"),r.get("fail"),r.get("error"))
print("\n".join(x[:int(sys.argv[3]) if len(sys.argv)>3 else 400] for x in out[:30]))
