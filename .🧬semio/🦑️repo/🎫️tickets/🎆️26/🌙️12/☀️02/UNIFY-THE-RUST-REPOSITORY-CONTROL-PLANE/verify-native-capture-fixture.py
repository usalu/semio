import copy
import hashlib
import json
from pathlib import Path

root=Path(__file__).parent
fixture=json.loads((root/"native-capture-observed.json").read_text())
schema=Path("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🔖️stamps/🧬️schema/🔣️.json")
assert hashlib.sha256(schema.read_bytes()).hexdigest()==fixture["protocolSha256"]
protocol=json.loads(schema.read_bytes())["definitions"]["Protocol"]["const"]
for case in fixture["cases"]:
    rows=copy.deepcopy(fixture["raw"])
    for change in case["changes"]: rows[change["index"]]["fact"]["sha256"]=change["sha256"]
    groups=[(key,row) for key,row in protocol["inferrers"].items() if key not in protocol["derived"] or key in case["active"]]
    facts=[[r["kind"],r["path"],r["fact"]["sha256"]] for r in rows if not any(x in r["path"] for x in protocol["none"]) and not any(x in r["path"] for _,g in groups for x in g["sources"])]
    facts += [["stamp","inferrer:"+key,case["active"].get(key,row["stamp"])] for key,row in groups]
    facts.sort(key=lambda row:(row[1],row[2]))
    assert facts==case["facts"],case["name"]
    digest=hashlib.sha256(json.dumps(facts,ensure_ascii=False,separators=(",",":")).encode()).hexdigest()
    assert digest==case["sha256"],case["name"]
print("retained snapshot fixture: 6 independent classification and digest checks passed")
