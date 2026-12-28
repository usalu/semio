from pathlib import Path
import hashlib, json, tomllib
root=Path.home()/".l/3f08"
lock=root/"c/59a3487fa73b/🌎️hub/Cargo.lock"
registry=root/"x/p-16c1dec9/m/cargo/home/registry"
ns="index.crates.io-1949cf8c6b5b557f"
packages=[p for p in tomllib.loads(lock.read_text())["package"] if p.get("source","").startswith("registry+")]
def index_path(n):
 n=n.lower(); return n if len(n)==1 else "2/"+n if len(n)==2 else "3/"+n[0]+"/"+n if len(n)==3 else n[:2]+"/"+n[2:4]+"/"+n
issues=[]; bytes_hashed=0
for p in packages:
 name,version,expected=p["name"],p["version"],p.get("checksum"); tag=name+"@"+version
 archive=registry/"cache"/ns/(name+"-"+version+".crate")
 try:
  h=hashlib.sha256()
  with archive.open("rb") as f:
   while chunk:=f.read(1024*1024): h.update(chunk);bytes_hashed+=len(chunk)
  if h.hexdigest()!=expected:issues.append([tag,"archive checksum mismatch"])
 except FileNotFoundError: issues.append([tag,"archive missing"])
 index=registry/"index"/ns/".cache"/index_path(name)
 try:
  rows=[]
  for item in index.read_bytes().split(bytes([0])):
   if item.startswith(b"{"):
    try: rows.append(json.loads(item))
    except (ValueError,UnicodeDecodeError):pass
  row=next((x for x in rows if x.get("vers")==version and x.get("name","").lower()==name.lower()),None)
  if row is None:issues.append([tag,"index version missing"])
  elif row.get("cksum")!=expected:issues.append([tag,"index checksum mismatch"])
 except FileNotFoundError:issues.append([tag,"index missing"])
 src=registry/"src"/ns/(name+"-"+version)
 if not (src/"Cargo.toml").is_file():issues.append([tag,"extracted manifest missing"])
print(json.dumps({"packages":len(packages),"archiveBytesHashed":bytes_hashed,"issues":issues},ensure_ascii=False))
