import json,re,sys
rows=json.load(sys.stdin)
def check(v):
 if v["before"]!=v["after"]:return False
 found=[x for x in v["rows"] if x["image"]==v["image"]]
 if len(found)!=1:return False
 d=v["device"]; entities=found[0]["entities"];names=[e["device"] for e in entities];mounts=[e for e in entities if e["mount"] is not None]
 if len(set(names))!=len(names) or sum(e["device"]==d and e["mount"] is None for e in entities)!=1:return False
 if any(not re.fullmatch(re.escape(d)+r"(?:s[0-9]+)*",n) for n in names):return False
 if len(mounts)!=1 or mounts[0]["mount"]!="/Volumes/"+v["name"] or not re.fullmatch(re.escape(d)+r"(?:s[0-9]+)+",mounts[0]["device"]):return False
 return all(not any(re.fullmatch(re.escape(d)+r"(?:s[0-9]+)*",e["device"]) for e in x["entities"]) for x in v["rows"] if x is not found[0])
print(json.dumps({row["id"]:check(row["input"]) for row in rows}))
