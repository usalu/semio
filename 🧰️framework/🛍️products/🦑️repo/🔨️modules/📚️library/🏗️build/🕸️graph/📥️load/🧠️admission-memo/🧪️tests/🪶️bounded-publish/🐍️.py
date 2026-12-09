"""🐍️ Independent oracle of the bounded memo publish: loads the memo with the Python json library and answers, for every owner, the rows its indexes name, as canonical texts, so the test compares them with the rows the owner was given."""
import json,sys
request=json.load(sys.stdin)
with open(request["path"],encoding="utf8") as file:
    memo=json.load(file)
canonical=lambda value:json.dumps(value,sort_keys=True,ensure_ascii=False,separators=(",",":"))
inventory=memo.get("inventory")
paths=[]
for parent,name in inventory or []:
    paths.append((paths[parent] if parent>=0 else "")+"/"+name)
def restore(stored):
    if isinstance(stored,list):
        kind,directory,name,fact=stored
        return {"kind":kind,"path":(paths[directory] if directory>=0 else "")+"/"+name,"fact":fact}
    return stored
observations=[restore(row) for row in memo["observations"]]
print(json.dumps({"version":memo["version"],"observations":len(observations),"owners":[{"suffix":owner["suffix"],"rows":[canonical(observations[at]) for at in owner["rows"]]} for owner in memo["owners"]]}))
