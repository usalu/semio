"""🚶 Walks a worker's tree through the mesh `listing` verb and keeps files written since a cutoff that differ from this tree.
Usage: python3 walk.py <origin> <sinceMs> <out.json>"""
import hashlib, json, os, subprocess, sys, time

ROOT = "/Users/ueli/Documents/semio"
REPO = os.path.expanduser("~/.local/share/semio/launcher/bin/repo")
SKIP = {".git", ".cache", "node_modules", "target", "dist", "🗑️generated", ".l", "DerivedData", ".venv", "__pycache__", "🗑generated", ".nx"}
origin, since, out = sys.argv[1], float(sys.argv[2]), sys.argv[3]


def call(verb, payload):
    for attempt in range(3):
        run = subprocess.run([REPO, "fleet", "mesh", "call", origin, verb, "--json", "--input=" + json.dumps(payload, ensure_ascii=False)], capture_output=True, text=True, cwd=ROOT)
        try:
            return json.loads(run.stdout)["result"]
        except Exception:
            error = (run.stdout + run.stderr)[-400:]
            if "exceeds the bound" in error:
                return None
            time.sleep(5)
    raise SystemExit(f"{verb} failed: {error}")


def ignored(paths):
    run = subprocess.run(["git", "check-ignore", "--stdin", "-z"], input="\0".join(paths) + "\0", capture_output=True, text=True, cwd=ROOT)
    return set(run.stdout.split("\0"))


saved = json.load(open(out)) if os.path.exists(out) and "queue" in json.load(open(out)) else {"queue": [""], "found": [], "listed": 0}
queue, found, listed, calls, step = saved["queue"], saved["found"], saved["listed"], 0, 250
while queue:
    batch, queue = queue[:step], queue[step:]
    result = call("listing", {"dirs": batch})
    if result is None:
        if step == 1:
            print(f"too large to list: {batch[0]}", flush=True)
        else:
            queue, step = batch + queue, step // 2
        continue
    step = min(250, step + 20)
    calls += 1
    queue = result["rest"] + queue
    directories, candidates = [], []
    for row in result["rows"]:
        for name, kind, size, mtime in row.get("entries", []):
            path = f"{row['dir']}/{name}" if row["dir"] else name
            if kind == "d" and name not in SKIP:
                directories.append(path)
            elif kind == "f" and mtime >= since:
                local = os.path.join(ROOT, path)
                candidates.append((path, size, mtime, os.path.getsize(local) if os.path.isfile(local) else None))
    listed += len(result["rows"])
    drop = ignored(directories + [c[0] for c in candidates]) if directories or candidates else set()
    queue += [d for d in directories if d not in drop]
    found += [c for c in candidates if c[0] not in drop]
    json.dump({"listed": listed, "queue": queue, "found": found}, open(out, "w"), ensure_ascii=False)
    print(f"{calls} calls, {listed} directories, {len(queue)} queued, {len(found)} recent files", flush=True)
print("done", flush=True)
