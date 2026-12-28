import base64, hashlib, json, os, subprocess, sys
from pathlib import Path

workspace = Path.cwd().resolve()
request = json.dumps({"paths": sys.argv[1:]}, ensure_ascii=False)
process = subprocess.run(["repo", "fleet", "mesh", "call", "g1-server", "read", "--input=" + request, "--json"], capture_output=True, text=True, timeout=90)
start = next((i for i in range(len(process.stdout)) if process.stdout.startswith('{"ok"', i)), -1)
if start < 0:
    raise SystemExit(f"Fleet read returned {process.returncode}: {process.stdout[-600:]} {process.stderr[-600:]}")
answer = json.JSONDecoder().raw_decode(process.stdout[start:])[0]
for row in answer["result"]["rows"]:
    name = row["path"]
    if "base64" not in row:
        print("ABSENT", name, {k: v for k, v in row.items() if k != "base64"})
        continue
    data = base64.b64decode(row["base64"], validate=True)
    if hashlib.sha256(data).hexdigest() != row["sha256"] or len(data) != row["bytes"]:
        raise SystemExit(f"Hub content differs from its inventory: {name}")
    target = workspace / name
    if target.exists():
        print("SAME" if target.read_bytes() == data else "DIFFERS", name)
        continue
    target.parent.mkdir(parents=True, exist_ok=True)
    with os.fdopen(os.open(target, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o644), "wb") as file:
        file.write(data)
    print("CREATED", name)
if answer["result"].get("rest"):
    print("REST", answer["result"]["rest"])
