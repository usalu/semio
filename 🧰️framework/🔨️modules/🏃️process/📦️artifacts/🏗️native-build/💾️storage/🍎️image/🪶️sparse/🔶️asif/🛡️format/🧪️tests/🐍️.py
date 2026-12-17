import json,re,sys
rows=json.load(sys.stdin)
def eligible(v):
 if not v["image"].startswith("/") or v["before"]!=v["after"]:return False
 found=[x for x in v["rows"] if x["image"]==v["image"]]
 if len(found)!=1 or found[0]["mounts"] or found[0]["devices"]!=[v["device"]]:return False
 return all(not any(re.fullmatch(re.escape(v["device"])+r"(?:s[0-9]+)*",n) for n in x["devices"]) for x in v["rows"] if x is not found[0])
print(json.dumps({row["id"]:eligible(row["input"]) for row in rows}))
