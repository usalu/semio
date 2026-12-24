"""🛰️ Reads Rust sources and manifests of one folder from a fleet peer and writes those that are newer there than in the
live tree into a clone; the live tree is only read. Usage: take-newer-from-peer.py <peer> <folder> <clone root>"""
import base64, json, os, subprocess, sys

PEER, ROOT, CLONE = sys.argv[1], sys.argv[2], sys.argv[3]
files = [os.path.join(folder, name) for folder, folders, names in os.walk(ROOT) if "node_modules" not in folder and "/target" not in folder for name in names if name.endswith(".rs") or name == "Cargo.toml"]
todo, taken, compared = list(files), [], 0
while todo:
    batch, todo = todo[:60], todo[60:]
    answer = subprocess.run(["repo", "fleet", "mesh", "call", PEER, "read", "--input=-", "--json"], input=json.dumps({"paths": batch}), capture_output=True, text=True, timeout=300).stdout
    result = json.loads(answer)["result"]
    todo += [row if isinstance(row, str) else row["path"] for row in result.get("rest", [])]
    for row in result["rows"]:
        path = row["path"]
        if "base64" not in row or not os.path.exists(path):
            continue
        compared += 1
        body = base64.b64decode(row["base64"])
        if body != open(path, "rb").read() and row["mtimeMs"] / 1000 > os.path.getmtime(path):
            os.makedirs(os.path.dirname(os.path.join(CLONE, path)), exist_ok=True)
            with open(os.path.join(CLONE, path), "wb") as target:
                target.write(body)
            taken.append(path)
    if (compared // 60) % 20 == 0:
        print(f"{compared}/{len(files)} compared, {len(taken)} newer", flush=True)
print(f"done: {compared}/{len(files)} compared, {len(taken)} newer on {PEER} taken into {CLONE}")
for path in taken:
    print(path)
