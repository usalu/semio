"""🔎 Independently classify the minimal current catalogue terminal."""
import hashlib,json,os,sys
from pathlib import Path
root=Path(sys.argv[1]); identity=sys.argv[2]; implementation=sys.argv[3]
def load(path):
 try:return path.read_bytes()
 except FileNotFoundError:return None
pointer=load(root/"current.json");status="GENERATION_NONE_SEALED"
if pointer:
 p=json.loads(pointer);digest=p["manifest"];b=load(root/"m"/(str(digest)+".json")) if digest else None
 if b is not None:
  if hashlib.sha256(b).hexdigest()!=digest:status="GENERATION_CORRUPT"
  else:
   m=json.loads(b)
   if m["generation"]!=p["generation"]:status="GENERATION_CORRUPT"
   elif m["identity"]==identity:
    status="served-stale" if m["implementation"]!=implementation else "served-current"
    gb=load(root/"o"/(m["global"]+".json.br"))
    if gb is None or hashlib.sha256(gb).hexdigest()!=m["global"]:status="GENERATION_INCOMPLETE"
    else:
     for row in m["owners"].values():
      if row["kind"]!="unavailable":continue
      data=load(root/"o"/(row["fragment"]+".json.br"))
      if data is None:status="GENERATION_INCOMPLETE";break
      if hashlib.sha256(data).hexdigest()!=row["fragment"]:status="GENERATION_CORRUPT";break
print(status)
