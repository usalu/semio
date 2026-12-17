import json,sys
rows=json.load(sys.stdin)
def same(a,b):
 return a["dev"]==b["dev"] and a["ino"]==b["ino"] and a["format"]==b["format"] and (("size" not in a and "size" not in b) if a["format"]=="asif" else ("size" in a and a["size"]==b.get("size")))
print(json.dumps({row["id"]:same(row["before"],row["after"]) for row in rows}))
