"""🔮️ Independent oracle of the stage image need: reads the vectors and the schema policy named in the arguments and prints the need per row."""
import json,re,sys

vectors,schema=(json.load(open(path,encoding="utf-8")) for path in sys.argv[1:3])
def policy(node):
    if isinstance(node,dict):
        if "imageNeedPattern" in node:
            return node
        node=list(node.values())
    return next((found for child in node if (found:=policy(child))),None) if isinstance(node,list) else None

rule=policy(schema)

def need(row):
    failure,stage,live=row["failure"],row["stage"],row["live"]
    if not failure or failure["stage"]!=stage:
        return None
    found=re.search(rule["imageNeedPattern"],failure.get("fault",""))
    if not found:
        return None
    inputs={entry["name"]:entry["digest"] for entry in live["stages"]} if live else {}
    applies=not live or failure["digest"]==live["digest"] or failure["code"] in rule["resourceBackoffCodes"] or failure["stageDigest"]==inputs.get(stage)
    return int(found.group(1)) if applies else None

print(json.dumps([need(row) for row in vectors]))
