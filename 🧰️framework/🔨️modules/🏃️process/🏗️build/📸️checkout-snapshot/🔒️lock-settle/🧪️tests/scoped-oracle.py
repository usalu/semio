import json,sys
rows=json.load(open(sys.argv[1],encoding="utf8"))
results=[]
strict="--strict" in sys.argv[2:]
for row in rows:
 files=set(row["files"])
 roots=sorted(p[:-11].rstrip("/") for p in files if (p=="Cargo.lock" or p.endswith("/Cargo.lock")) and p[:-10]+"Cargo.toml" in files)
 chosen=[]
 refusal=None if row["manifests"] else "empty-manifests"
 for manifest in row["manifests"]:
  owner=row["owners"].get(manifest,"")
  root=owner[:-11].rstrip("/") if owner.endswith("Cargo.toml") else None
  if manifest not in files: refusal="missing-manifest"; break
  if root is None: refusal="missing-owner"; break
  if root not in roots: refusal="missing-owner-lock"; break
  chosen.append(root)
 else:
  if chosen: roots=sorted(set(chosen))
 results.append({"roots":[] if refusal else roots,"refusal":refusal} if strict else roots)
print(json.dumps(results))
