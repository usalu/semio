"""🚶 Walks a worker's whole shared tree through the mesh `listing` verb (read-only) and records how it differs from this tree, in both directions.
Usage: python3 -I m02-full-compare-2026-12-26.py <origin> <sinceMs> <state.json>"""
import json, os, subprocess, sys, time

ROOT = "/Users/ueli/Documents/semio"
REPO = os.path.expanduser("~/.local/share/semio/launcher/bin/repo")
SKIP = {".git", ".cache", "node_modules", "🗑️generated", "🗑generated"}
origin, since, out = sys.argv[1], float(sys.argv[2]), sys.argv[3]


def call(payload):
    error = ""
    for attempt in range(4):
        run = subprocess.run([REPO, "fleet", "mesh", "call", origin, "listing", "--json", "--language=en", "--input=" + json.dumps(payload, ensure_ascii=False)], capture_output=True, text=True, cwd=ROOT)
        try:
            return json.loads(run.stdout)["result"]
        except Exception:
            error = (run.stdout + run.stderr)[-400:]
            print(f"retry {attempt}: {error[-200:]}", flush=True)
            if "exceeds the bound" in error:
                return None
            time.sleep(10)
    raise SystemExit(f"listing failed: {error}")


def tracked():
    run = subprocess.run(["git", "--no-optional-locks", "ls-files", "-z"], capture_output=True, text=True, cwd=ROOT)
    names = set(run.stdout.split("\0"))
    for name in list(names):
        while "/" in name:
            name = name.rsplit("/", 1)[0]
            names.add(name)
    return names


TRACKED = tracked()


def ignored(paths):
    if not paths:
        return set()
    run = subprocess.run(["git", "--no-optional-locks", "check-ignore", "--no-index", "--stdin", "-z"], input="\0".join(paths) + "\0", capture_output=True, text=True, cwd=ROOT)
    return set(run.stdout.split("\0")) - TRACKED


def local(path):
    return os.path.join(ROOT, path) if path else ROOT


state = json.load(open(out)) if os.path.exists(out) else {"queue": [""], "rows": [], "errors": [], "listed": 0, "files": 0}
queue, step, calls, limit = state["queue"], 250, 0, 300
PRIORITY = ("✏️s", "🏢️semio-tech", "🌎️hub")
first_only = os.environ.get("M02_PRIORITY_ONLY") == "1"
while queue:
    queue.sort(key=lambda d: d.split("/")[0] not in PRIORITY)
    if first_only and queue[0].split("/")[0] not in PRIORITY:
        break
    batch, queue = queue[:step], queue[step:]
    if first_only:
        queue, batch = [d for d in batch if d.split("/")[0] not in PRIORITY] + queue, [d for d in batch if d.split("/")[0] in PRIORITY]
    started = time.time()
    result = call({"dirs": batch})
    mesh = time.time() - started
    if result is None:
        if step == 1:
            state["errors"].append([batch[0], "too large"])
        else:
            queue, step, limit = batch + queue, step // 2, max(50, step - 20)
            print(f"too large at {len(batch)}", flush=True)
        continue
    step = min(limit, step + 10)
    calls += 1
    rest = result["rest"]
    queue = rest + queue
    directories, found = [], []
    for row in result["rows"]:
        base = row["dir"]
        if row.get("error"):
            state["errors"].append([base, row["error"]])
            continue
        if row.get("truncated") or row.get("cut"):
            state["errors"].append([base, "cut"])
        remote = set()
        for name, kind, size, mtime in row.get("entries", []):
            path = f"{base}/{name}" if base else name
            remote.add(name)
            if name in SKIP:
                continue
            if kind == "d":
                directories.append(path)
                continue
            state["files"] += 1
            try:
                info = os.lstat(local(path))
            except OSError:
                info = None
            if info is None:
                found.append([path, "m02-only", kind, size, mtime, None, None])
            elif kind == "f":
                if info.st_size != size:
                    found.append([path, "size", kind, size, mtime, info.st_size, info.st_mtime * 1000])
                elif mtime >= since:
                    found.append([path, "recent", kind, size, mtime, info.st_size, info.st_mtime * 1000])
        try:
            extra = []
            with os.scandir(local(base)) as entries:
                for entry in entries:
                    if entry.name in remote or entry.name in SKIP:
                        continue
                    path = f"{base}/{entry.name}" if base else entry.name
                    extra.append((path, entry.path, entry.is_dir(follow_symlinks=False)))
            drop = ignored([path for path, _, _ in extra])
            for path, full, folder in extra:
                    if path in drop:
                        continue
                    if folder:
                        for top, dirs, files in os.walk(full):
                            dirs[:] = [d for d in dirs if d not in SKIP]
                            relative = os.path.relpath(top, ROOT)
                            drop = ignored([f"{relative}/{d}" for d in dirs])
                            dirs[:] = [d for d in dirs if f"{relative}/{d}" not in drop]
                            for name in files:
                                info = os.lstat(os.path.join(top, name))
                                found.append([f"{relative}/{name}", "hub-only", "f", None, None, info.st_size, info.st_mtime * 1000])
                    else:
                        info = os.lstat(full)
                        found.append([path, "hub-only", "f", None, None, info.st_size, info.st_mtime * 1000])
        except OSError:
            pass
    drop = ignored(directories + [row[0] for row in found])
    queue += [d for d in directories if d not in drop]
    state["rows"] += [row for row in found if row[0] not in drop]
    state["listed"] += len(result["rows"]) 
    state["queue"] = queue
    if calls % 3 == 1 or not queue:
        json.dump(state, open(out, "w"), ensure_ascii=False)
        print(f"{calls} calls, {state['listed']} directories, {len(queue)} queued, {state['files']} files, {len(state['rows'])} rows, {time.time() - started:.1f}s (mesh {mesh:.1f}s)", flush=True)
state["queue"] = queue
json.dump(state, open(out, "w"), ensure_ascii=False)
print("done", flush=True)
