import json,sys
rows=json.load(open(sys.argv[1],encoding="utf8"))
results=[]
for row in rows:
 files=set(row["files"])
 roots=sorted(p[:-11].rstrip("/") for p in files if (p=="Cargo.lock" or p.endswith("/Cargo.lock")) and p[:-10]+"Cargo.toml" in files)
 chosen=[]
 for manifest in row["manifests"]:
  owner=row["owners"].get(manifest,"")
  root=owner[:-11].rstrip("/") if owner.endswith("Cargo.toml") else None
  if manifest not in files or root not in roots: break
  chosen.append(root)
 else:
  if chosen: roots=sorted(set(chosen))
 results.append(roots)
print(json.dumps(results))
