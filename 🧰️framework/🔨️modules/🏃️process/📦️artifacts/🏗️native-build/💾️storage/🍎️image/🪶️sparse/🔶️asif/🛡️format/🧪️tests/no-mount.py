import json,re,sys
rows=json.load(sys.stdin)
def choose(v):
 e=v["entries"];i=v["info"];n=v["expectedBytes"]
 if len(e)!=1:return None
 a=e[0];name=a["device"]
 if not re.fullmatch(r"disk[0-9]+",name):return None
 if a["content"] or a["size"]!=n or i!={"device":name,"parent":name,"bus":"Disk Image","kind":"Virtual","whole":True,"internal":False,"mount":"","content":"","size":n}:return None
 return "/dev/"+name
print(json.dumps({row["id"]:choose(row["input"]) for row in rows}))
