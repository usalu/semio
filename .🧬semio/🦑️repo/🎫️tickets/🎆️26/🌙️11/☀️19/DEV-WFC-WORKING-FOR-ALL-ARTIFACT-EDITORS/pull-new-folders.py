"""🚚 Copies folders that a machine created but never published: only files absent here, each checked against its digest. Usage: python3 pull-new-folders.py <origin> <folder…>"""
import base64, hashlib, json, os, subprocess, sys

origin, dirs, files = sys.argv[1], sys.argv[2:], []
def call(verb, body):
    done = subprocess.run(["repo", "fleet", "mesh", "call", origin, verb, "--input=-", "--json"], input=json.dumps(body), capture_output=True, text=True, timeout=90)
    return json.loads(done.stdout.strip().splitlines()[0])["result"]
while dirs:
    batch, dirs = dirs[:32], dirs[32:]
    for row in call("listing", {"dirs": batch})["rows"]:
        for name, kind, *_ in row.get("entries", []):
            (dirs if kind == "d" else files).append(f"{row['dir']}/{name}")
absent = [path for path in files if not os.path.exists(path)]
for start in range(0, len(absent), 8):
    for row in call("read", {"paths": absent[start:start + 8]})["rows"]:
        data = base64.b64decode(row["base64"])
        assert hashlib.sha256(data).hexdigest() == row["sha256"], row["path"]
        os.makedirs(os.path.dirname(row["path"]), exist_ok=True)
        open(row["path"], "xb").write(data)
        print("added", row["path"])
print(len(files), "files there,", len(absent), "were absent here")
