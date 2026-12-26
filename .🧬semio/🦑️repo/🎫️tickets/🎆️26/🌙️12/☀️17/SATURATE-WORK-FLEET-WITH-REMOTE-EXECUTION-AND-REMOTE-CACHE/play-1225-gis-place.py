import base64, hashlib, json, os, shutil, subprocess, sys
ROOT = "/Users/ueli/Documents/semio"
G = sys.argv[1]
rows = json.load(open(G + "/gis-m07-files.json"))
trees = json.load(open(G + "/gis-trees.json"))
missing = sorted(p for p in set(trees["remote"]) - set(trees["local"]) if trees["remote"][p][0] == "f" and "/.🧾️store/" not in p)
mirror = next(p for p in rows if "👁️viewer" in p and p.endswith("🪞️mirror/🦀️.rs"))
claim = subprocess.run(["repo", "claim", "add", *missing, mirror, "--note=place gis free-placement change held only on g1-m07", "--language=en"], cwd=ROOT, capture_output=True, text=True)
print(claim.stdout[-2000:], claim.stderr[-1500:])
if claim.returncode:
    raise SystemExit("claim refused")
for path in missing:
    data = base64.b64decode(rows[path]["base64"])
    assert hashlib.sha256(data).hexdigest() == rows[path]["sha256"], path
    full = os.path.join(ROOT, path)
    assert not os.path.exists(full), path
    os.makedirs(os.path.dirname(full), exist_ok=True)
    open(full, "xb").write(data)
    assert hashlib.sha256(open(full, "rb").read()).hexdigest() == rows[path]["sha256"], path
    print("placed", len(data), rows[path]["sha256"][:12], path)
backup = os.path.join(ROOT, G, "backup-gis", mirror)
os.makedirs(os.path.dirname(backup), exist_ok=True)
shutil.copy2(os.path.join(ROOT, mirror), backup)
data = base64.b64decode(rows[mirror]["base64"])
open(os.path.join(ROOT, mirror), "wb").write(data)
assert hashlib.sha256(open(os.path.join(ROOT, mirror), "rb").read()).hexdigest() == rows[mirror]["sha256"]
print("merged", mirror)
