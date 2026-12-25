"""The units a build looked up since a time (u/y/lookups*.jsonl): whether each key is in the unit cache (u/e/<first two>/<key>), and, with a folder, a copy of the energy
libraries with their keys out of the image.
usage: python3 -I units.py <since HH:MM> [<copy folder>]"""
import glob, json, os, shutil, sys, time
M = os.path.expanduser("~/.l/3f08/x/p-16c1dec9/m/u"); since = time.mktime(time.strptime(time.strftime("%Y-%m-%d ") + sys.argv[1], "%Y-%m-%d %H:%M")) * 1000
rows = {}
for name in ("lookups.1.jsonl", "lookups.jsonl"):
    path = os.path.join(M, "y", name)
    for line in open(path, errors="replace") if os.path.exists(path) else []:
        try: row = json.loads(line)
        except ValueError: continue
        if row["atMs"] >= since and row.get("key"): rows[row["key"]] = row.get("crate", "?")
stored = [key for key in rows if os.path.isdir(os.path.join(M, "e", key[:2], key))]
energy = [key for key in stored if "energy" in rows[key]]
print(f"[units] {len(rows)} keys since {sys.argv[1]}: {len(stored)} stored; energy {len(energy)} of {sum('energy' in c for c in rows.values())}")
if len(sys.argv) > 2:
    objects = {}
    for folder, _, names in os.walk(os.path.expanduser("~/.cache/semio/cas")):
        for name in names:
            stem = name.split(".")[0]
            if len(stem) >= 60: objects[stem if len(stem) == 64 else os.path.basename(folder) + stem] = os.path.join(folder, name)
    copied = missing = 0
    for key in energy:
        entry = json.load(open(sorted(glob.glob(os.path.join(M, "e", key[:2], key, "*.json")))[-1], encoding="utf-8"))
        target = os.path.join(sys.argv[2], f"{rows[key]}-{key}")
        os.makedirs(target, exist_ok=True)
        json.dump(entry, open(os.path.join(target, "entry.json"), "w", encoding="utf-8"))
        for output in entry["outputs"]:
            if not output["name"].endswith(".rlib"): continue
            if output["sha256"] in objects: shutil.copyfile(objects[output["sha256"]], os.path.join(target, output["name"].replace("@@semio-extra@@", "")))  ; copied += 1
            else: missing += 1
    print(f"[units] {copied} energy rlibs copied to {sys.argv[2]}, {missing} missing")
