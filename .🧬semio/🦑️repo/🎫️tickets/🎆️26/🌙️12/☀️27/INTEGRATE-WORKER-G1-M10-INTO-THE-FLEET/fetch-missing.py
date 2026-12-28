"""🔎️ Asks every reachable peer over the fleet mesh for paths that are missing here and writes what it finds outside the tree (peers/<origin>/<path>). Usage: fetch-missing.py <paths.txt> <out>."""
import base64, concurrent.futures as pool, hashlib, json, os, subprocess, sys
paths = [line for line in open(sys.argv[1], encoding="utf8").read().split("\n") if line]; out = sys.argv[2]
peers = sys.argv[3].split(",") if len(sys.argv) > 3 else ["g1-m01","g1-m02","g1-m03","g1-m05","g1-m06","g1-m07","g1-m08","g1-m11","g1-m12","g1-m14","g1-m15","g1-m16","g1-m17","g1-m18","g1-m20","g1-m21","g1-m22","g1-server"]
def ask(peer):
    rows = []
    for i in range(0, len(paths), 8):
        run = subprocess.run(["repo", "fleet", "mesh", "call", peer, "read", "--input=" + json.dumps({"paths": paths[i:i + 8]}, ensure_ascii=False)], capture_output=True, text=True, env={**os.environ, "SEMIO_LANGUAGE": "en"})
        try: rows += json.loads(run.stdout)["result"]["rows"]
        except (ValueError, KeyError, TypeError): return peer, rows, (run.stdout + run.stderr)[:200]
    return peer, rows, ""
found = {}
with pool.ThreadPoolExecutor(4) as workers:
    for peer, rows, failure in workers.map(ask, peers):
        if failure: print("FAILED", peer, failure.replace("\n", " "))
        for row in rows:
            text = row.get("text") if row.get("text") is not None else row.get("base64") or row.get("content") or row.get("data")
            if text is None: continue
            data = text.encode() if row.get("text") is not None else base64.b64decode(text)
            goal = os.path.join(out, peer, row["path"]); os.makedirs(os.path.dirname(goal), exist_ok=True); open(goal, "wb").write(data)
            found.setdefault(row["path"], {}).setdefault(hashlib.sha256(data).hexdigest()[:10], []).append(peer)
        if not failure and peer == peers[0]: print("shape", {k: str(v)[:60] for k, v in (rows[0] if rows else {}).items()})
for path in paths: print(path[-95:], found.get(path, "NOWHERE"))
