"""📥️ Places source files that another machine published and this replica has not applied yet. Only creates files that do not exist, only the newest fleet bytes, verified by digest; Shooting and icon renderer files of this machine are left out. Usage: place-missing-sources.py [--apply]"""
import hashlib, json, os, sys

root = os.path.abspath(os.path.join(os.path.dirname(__file__), *[".."] * 7))
store = "/Volumes/semio-store/v1"
newest = {}
for origin in os.listdir(f"{store}/origins"):
    folder = f"{store}/origins/{origin}/segments"
    if not os.path.isdir(folder):
        continue
    for name in sorted(entry for entry in os.listdir(folder) if not entry.startswith("._"))[-3:]:
        with open(f"{folder}/{name}", encoding="utf8", errors="ignore") as lines:
            for line in lines:
                try:
                    row = json.loads(line)
                except ValueError:
                    continue
                path, clock = row.get("path"), row.get("hlc")
                if path and clock and (path not in newest or clock > newest[path]["hlc"]):
                    newest[path] = row
missing = [row for path, row in newest.items()
           if row["operation"] == "put" and row.get("kind") == "file" and int(row["hlc"][:13]) > 1797800000000
           and path.startswith(("✏️s/", "🧰️framework/")) and not row["hlc"].endswith("g1-m21")
           and "IconRenderHost" not in path and "🎥️shooting" not in path and not os.path.lexists(f"{root}/{path}")]
placed = 0
for row in missing:
    digest = row["sha256"]
    try:
        data = open(f"{store}/blobs/{digest[:2]}/{digest}", "rb").read()
    except OSError:
        continue
    if hashlib.sha256(data).hexdigest() != digest:
        continue
    print(row["hlc"][21:], row["path"][-110:])
    if "--apply" in sys.argv:
        target = f"{root}/{row['path']}"
        os.makedirs(os.path.dirname(target), exist_ok=True)
        try:
            descriptor = os.open(target, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o755 if row["executable"] else 0o644)
        except FileExistsError:
            continue
        with os.fdopen(descriptor, "wb") as out:
            out.write(data)
        placed += 1
print(len(missing), "missing,", placed, "placed")
