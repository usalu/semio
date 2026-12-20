"""🌳️ Independent model of the run-time closure of the sidecar roles: which roles are narrowed and which modules each role loads, read from the schema and the vectors given as arguments, without any sidecar code.
@see ../../🧬️schema/🔣️.json
@see ./🔣️.json
"""
import json,sys
POLICY=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]["Restart"]["const"]
VECTORS=json.load(open(sys.argv[2],encoding="utf-8"))
RUNTIME=POLICY["runtime"]
rows=[]
for row in VECTORS["loads"]:
    role=row["role"]
    rows.append({"role":role,"narrowed":role in RUNTIME["roles"],"loads":sorted(fragment.strip("/") for fragment,roles in RUNTIME["loads"].items() if role in roles)})
print(json.dumps(rows))
