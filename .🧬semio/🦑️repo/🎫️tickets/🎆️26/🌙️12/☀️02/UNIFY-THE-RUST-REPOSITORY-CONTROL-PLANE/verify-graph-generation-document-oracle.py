"""🔎 Evaluate the declared document mutations independently."""
import base64,copy,json,sys
corpus=json.load(open(sys.argv[1]));material=json.load(open(sys.argv[2]));docs={k:json.loads(base64.b64decode(material[k])) for k in ("manifest","pointer")}
def units(s):return len(s.encode("utf-16-le"))//2
def text(s,limit):return isinstance(s,str) and 0<units(s)<=limit
def evaluate(c):
 d=copy.deepcopy(docs[c["scope"]])
 if "renameOwner" in c:d["owners"][c["renameOwner"]]=d["owners"].pop("p0")
 for edit in c["sets"]:
  obj=d
  for key in edit["path"][:-1]:obj=obj[key]
  obj[edit["path"][-1]]=edit["value"]
 if c["scope"]=="manifest":
  for name,row in d["owners"].items():
   if not text(name,4096) or not text(row["root"],4096) or not isinstance(row["targets"],list) or not all(isinstance(x,str) for x in row["targets"]):return False
   reads=row.get("reads",{});
   if not isinstance(reads,dict):return False
   for key,values in reads.items():
    if key=="lock":
     if values is not True:return False
     continue
    if key not in ("owners","paths","packages","modules","workspaces") or not isinstance(values,list) or not 1<=len(values)<=65536 or not all(text(x,4096) for x in values) or any(a>=b for a,b in zip(values,values[1:])):return False
  return True
 if "reason" in d and not text(d["reason"],256):return False
 if "verified" in d:
  x=d["verified"];n=x.get("count");at=x.get("atMs");b=x.get("owners");
  if set(x)!={"count","atMs","owners"} or type(n)is not int or not 0<=n<=65536 or type(at)is not int or not 0<=at<=9007199254740991 or not isinstance(b,str):return False
  try:decoded=base64.b64decode(b,validate=True)
  except Exception:return False
  if base64.b64encode(decoded).decode()!=b or len(decoded)!=(n+7)//8 or n%8 and decoded[-1]>>(n%8):return False
 return True
print(json.dumps([{"id":c["id"],"accept":evaluate(c)} for c in corpus["cases"]],separators=(",",":")))
