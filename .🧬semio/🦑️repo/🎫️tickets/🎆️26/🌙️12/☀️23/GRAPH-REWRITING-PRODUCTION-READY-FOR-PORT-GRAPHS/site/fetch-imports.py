"""📥️ Finds relative imports of the site's copy whose files have not reached this machine and places them in the copy from the fleet peer with the newest one. Usage: python3 fetch-imports.py <copy> <folder>…"""
import base64, json, os, re, subprocess, sys
copy = os.path.expanduser(sys.argv[1])
peers = ("g1-m02", "g1-m15", "g1-m20", "g1-m17", "g1-m22", "g1-m14", "g1-m16")
pattern = re.compile(r'''(?:from|import)\s*\(?\s*["'](\.{1,2}/[^"']+?\.(?:tsx?|json|css|mjs))["']''')
def missing():
    found = set()
    for area in sys.argv[2:]:
        for folder, names, files in os.walk(os.path.join(copy, area)):
            names[:] = [name for name in names if name not in ("node_modules", "target", "🧪️tests", "🗑️generated", "🤖️generated")]
            for name in files:
                if name.endswith((".ts", ".tsx")) and ".test." not in name:
                    for path in pattern.findall(open(os.path.join(folder, name), encoding="utf8").read()):
                        target = os.path.normpath(os.path.join(folder, path))
                        if not os.path.exists(target) and target.startswith(copy):
                            found.add(os.path.relpath(target, copy))
    return sorted(found)
tried = set()
while True:
    wanted = [path for path in missing() if path not in tried]
    if not wanted: break
    tried.update(wanted)
    best = {}
    for peer in peers:
        for start in range(0, len(wanted), 16):
            done = subprocess.run(["repo", "fleet", "mesh", "call", peer, "read", "--input=" + json.dumps({"paths": wanted[start:start + 16]}, ensure_ascii=False), "--json"], capture_output=True, text=True, env={**os.environ, "SEMIO_LANGUAGE": "en"})
            try: rows = json.loads(done.stdout)["result"]["rows"]
            except Exception: continue
            for row in rows:
                if "base64" in row and row["mtimeMs"] > best.get(row["path"], {"mtimeMs": 0})["mtimeMs"]: best[row["path"]] = {**row, "peer": peer}
    for path in wanted:
        if path in best:
            os.makedirs(os.path.dirname(os.path.join(copy, path)), exist_ok=True)
            open(os.path.join(copy, path), "wb").write(base64.b64decode(best[path]["base64"]))
        print("placed from " + best[path]["peer"] if path in best else "nowhere", path[-110:])
