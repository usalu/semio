"""🌳️ Independent model of the run-time closure of the sidecar roles: which roles are narrowed, which modules each role loads and which of them are threads of a feature, read from the schema and the vectors given as arguments, without any sidecar code.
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
for row in VECTORS["spawned"]:
    loaded=sorted(fragment.strip("/") for fragment,roles in RUNTIME["loads"].items() if row["role"] in roles)
    rows.append({"role":row["role"],"threads":[path for path in loaded if any(path.startswith(folder+"/") for folder in row["folders"])]})
print(json.dumps(rows))
