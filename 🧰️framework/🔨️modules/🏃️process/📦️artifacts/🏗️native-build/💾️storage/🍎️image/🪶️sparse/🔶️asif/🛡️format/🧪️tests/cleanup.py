import json,re,sys
rows=json.load(sys.stdin)
def check(v):
 if v["before"]!=v["after"]:return False
 found=[x for x in v["rows"] if x["image"]==v["image"]]
 if len(found)!=1 or found[0]["mounts"]:return False
 d=v["device"];devices=found[0]["devices"]
 if devices.count(d)!=1 or any(not re.fullmatch(re.escape(d)+r"(?:s[0-9]+)*",n) for n in devices):return False
 return all(not any(re.fullmatch(re.escape(d)+r"(?:s[0-9]+)*",n) for n in x["devices"]) for x in v["rows"] if x is not found[0])
print(json.dumps({row["id"]:check(row["input"]) for row in rows}))
