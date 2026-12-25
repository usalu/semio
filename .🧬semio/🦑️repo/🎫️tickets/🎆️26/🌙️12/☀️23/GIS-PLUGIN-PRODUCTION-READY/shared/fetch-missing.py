"""📥️ Finds crates that a workspace of this checkout names but that have not arrived on this machine, and places their files from the fleet. A file is placed only when two machines hold identical bytes and it does not exist here; nothing is overwritten. Ends with status 3 while a crate is still missing.

Usage: fetch-missing.py <workspace Cargo.toml>..."""
import base64, hashlib, json, os, subprocess, sys
from pip._vendor import tomli

PEERS = ("g1-m02", "g1-m15")
environment = {**os.environ, "SEMIO_LANGUAGE": "en"}

def call(peer, verb, request):
    done = subprocess.run(["repo", "fleet", "mesh", "call", peer, verb, "--input=" + json.dumps(request, ensure_ascii=False), "--json"], capture_output=True, text=True, env=environment, timeout=120)
    return json.loads(done.stdout)["result"]["rows"]

missing, seen, queue = set(), set(), [os.path.normpath(path) for path in sys.argv[1:]]
while queue:
    manifest = queue.pop()
    if manifest in seen:
        continue
    seen.add(manifest)
    if not os.path.exists(manifest):
        missing.add(os.path.dirname(manifest))
        continue
    data, folder = tomli.loads(open(manifest, encoding="utf8").read()), os.path.dirname(manifest)
    paths = [member for member in data.get("workspace", {}).get("members", []) if "*" not in member]
    tables = [data.get("workspace", {}), data, *data.get("target", {}).values()]
    for table in tables:
        for key in ("dependencies", "dev-dependencies", "build-dependencies"):
            paths += [spec["path"] for spec in table.get(key, {}).values() if isinstance(spec, dict) and "path" in spec]
    queue += [os.path.normpath(os.path.join(folder, path, "Cargo.toml")) for path in paths]
print(len(seen), "manifests read,", len(missing), "crates missing")
for crate in sorted(missing):
    home = crate.split("/📦️packages/")[0]
    folders, wanted = [home], []
    while folders:
        rows = call(PEERS[0], "listing", {"dirs": folders[:32]})
        folders = folders[32:]
        for row in rows:
            for name, kind, *_ in row.get("entries", []):
                path = row["dir"] + "/" + name
                (folders if kind == "d" else wanted).append(path)
    wanted = [path for path in wanted if not os.path.exists(path)]
    print(home, len(wanted), "files absent here")
    for start in range(0, len(wanted), 16):
        first, second = ({row["path"]: row for row in call(peer, "read", {"paths": wanted[start:start + 16]})} for peer in PEERS)
        for path, row in first.items():
            content = base64.b64decode(row.get("base64", ""))
            if "base64" not in row or hashlib.sha256(content).hexdigest() != row["sha256"] or second.get(path, {}).get("sha256") != row["sha256"]:
                print("  not identical on both machines:", path)
                continue
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "xb") as file:
                file.write(content)
            os.utime(path, (row["mtimeMs"] / 1000,) * 2)
            print("  placed", path[len(home):], len(content))
sys.exit(3 if any(not os.path.exists(crate + "/Cargo.toml") for crate in missing) else 0)
