"""🗃️ Independent model of the quarantine layout: computes the folder, the kept name and the relative location of every vector with `hashlib` and plain string rules, printing one JSON list for the TypeScript and Rust tests to compare.
@see ./🧬️schema/🔣️.json
@see ./🧪️tests/🧫️fixtures/🔣️.json
"""
import hashlib,json,re,sys
POLICY=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]["Policy"]["const"]
VECTORS=json.load(open(sys.argv[2],encoding="utf-8"))

def location(hlc,path):
    ms=hlc.split("-")[0]
    ms=ms if re.fullmatch(r"[0-9]{13}",ms) else POLICY["zeroMilliseconds"]
    digest=hashlib.sha256(f"{hlc}\n{path}".encode("utf-8")).hexdigest()[:POLICY["digestCharacters"]]
    name=path.split("/")[-1]
    if name==POLICY["manifestName"]:
        name=POLICY["reservedPrefix"]+name
    name="".join(list(name)[-POLICY["maximumNameCharacters"]:])
    folder=f"{ms}-{digest}"
    return {"hlc":hlc,"path":path,"folder":folder,"name":name,"relative":f"{POLICY['directory']}/{folder}/{name}"}

print(json.dumps([location(row["hlc"],row["path"]) for row in VECTORS],ensure_ascii=False))
