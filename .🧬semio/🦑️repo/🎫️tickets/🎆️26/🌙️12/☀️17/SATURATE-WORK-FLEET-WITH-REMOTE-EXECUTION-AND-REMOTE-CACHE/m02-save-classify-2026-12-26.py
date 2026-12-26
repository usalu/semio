"""💾️ Saves the bytes of every file of g1-m02 that differs from the hub (mesh `read` and `lost`, read-only) and classifies each against the journals, the snapshots and git history.
Usage: python3 -I m02-save-classify-2026-12-26.py <full-state.json> <work-dir>"""
import base64, collections, datetime, glob, hashlib, json, os, subprocess, sys, time

ROOT = "/Users/ueli/Documents/semio"
STORE = "/Users/Shared/semio-store/v1"
REPO = os.path.expanduser("~/.local/share/semio/launcher/bin/repo")
SAVE = os.path.expanduser("~/.local/share/semio/m02-before-restart-2026-12-26")
CUTOFF, LIMIT = 1798099200000, 1048576
state, work = json.load(open(sys.argv[1])), sys.argv[2]


def mesh(verb, payload, split=False):
    error = ""
    for attempt in range(4):
        run = subprocess.run([REPO, "fleet", "mesh", "call", "g1-m02", verb, "--json", "--language=en", "--input=" + json.dumps(payload, ensure_ascii=False)], capture_output=True, text=True, cwd=ROOT)
        try:
            return json.loads(run.stdout)["result"]
        except Exception:
            error = (run.stdout + run.stderr)[-400:]
            if split and "exceeds the bound" in error:
                return None
            time.sleep(10)
    raise SystemExit(f"{verb} failed: {error}")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def keep(relative, data):
    target = os.path.join(SAVE, "tree", relative)
    if len(target) > 255 or any(len(part.encode()) > 250 for part in relative.split("/")):
        target = os.path.join(SAVE, "long", sha(relative.encode())[:16], os.path.basename(relative)[-60:])
    os.makedirs(os.path.dirname(target), exist_ok=True)
    with open(target, "wb") as handle:
        handle.write(data)
    with open(target, "rb") as handle:
        if sha(handle.read()) != sha(data):
            raise SystemExit(f"verification failed: {relative}")
    return os.path.relpath(target, SAVE)


def hub(path):
    try:
        with open(os.path.join(ROOT, path), "rb") as handle:
            data = handle.read()
        return {"sha256": sha(data), "bytes": len(data), "mtimeMs": os.stat(os.path.join(ROOT, path)).st_mtime * 1000}
    except OSError:
        return None


ONLY = tuple(x for x in os.environ.get("M02_ONLY", "").split(",") if x)
rows = {row[0]: row for row in state["rows"] if not ONLY or row[0].startswith(ONLY)}
candidates = sorted(path for path, row in rows.items() if row[1] != "hub-only" and row[2] == "f")
others = sorted(path for path, row in rows.items() if row[1] != "hub-only" and row[2] != "f")
differing, refused, same = {}, {}, 0
small = [path for path in candidates if rows[path][3] <= LIMIT]
for path in candidates:
    if rows[path][3] > LIMIT:
        refused[path] = "above the 1 MiB read limit"
progress = os.path.join(work, "read-progress.json")
if os.path.exists(progress):
    held = json.load(open(progress))
    differing, refused, same = held["differing"], {**refused, **held["refused"]}, held["same"]
    done = set(held["done"])
else:
    done = set()
queue, budget, calls = [path for path in small if path not in done], 1500000, 0
while queue:
    batch, total = [], 0
    while queue and len(batch) < 150 and (not batch or total + rows[queue[0]][3] <= budget):
        total += rows[queue[0]][3]
        batch.append(queue.pop(0))
    result = mesh("read", {"paths": batch}, True)
    if result is None:
        if len(batch) == 1:
            refused[batch[0]] = "above the capture bound of the gate"
            done.add(batch[0])
        else:
            queue, budget = batch + queue, max(1, total // 2)
        continue
    budget = min(1500000, budget + 100000)
    queue = result["rest"] + queue
    for row in result["rows"]:
        path = row["path"]
        done.add(path)
        if row.get("error"):
            refused[path] = row["error"]
            continue
        data = base64.b64decode(row["base64"])
        if sha(data) != row["sha256"]:
            raise SystemExit(f"transfer mismatch: {path}")
        mine = hub(path)
        if mine and mine["sha256"] == row["sha256"]:
            same += 1
            continue
        differing[path] = {"path": path, "m02": {"sha256": row["sha256"], "bytes": row["bytes"], "mtimeMs": row["mtimeMs"]}, "hub": mine, "saved": keep(path, data)}
    calls += 1
    if calls % 5 == 0 or not queue:
        json.dump({"differing": differing, "refused": refused, "same": same, "done": sorted(done)}, open(progress, "w"), ensure_ascii=False)
    print(f"read: {len(queue)} left, {len(differing)} differing, {same} equal", flush=True)

lost, after = [], None
while True:
    page = mesh("lost", {"op": "list", "sinceMs": CUTOFF, "limit": 200, **({"after": after} if after else {})})
    lost += page["rows"]
    after = page.get("next")
    if not after:
        break
if ONLY:
    lost = [r for r in lost if str(r.get("path")).startswith(ONLY)]

paths = set(differing) | set(refused) | {p for p, r in rows.items() if r[1] == "hub-only"} | {r.get("path") for r in lost}
needles = [(path, json.dumps(path, ensure_ascii=False)) for path in paths if path]
history = collections.defaultdict(list)
for file in sorted(glob.glob(f"{STORE}/origins/*/segments/*.jsonl")):
    origin = file.split("/")[-3]
    with open(file, encoding="utf-8", errors="replace") as handle:
        for line in handle:
            start = line.find('"path":"')
            if start < 0:
                continue
            try:
                event = json.loads(line)
            except ValueError:
                continue
            if event.get("path") in paths:
                history[event["path"]].append((event["hlc"], origin, event.get("operation"), event.get("sha256"), event.get("base")))
for events in history.values():
    events.sort()
print(f"journal: {len(history)} of {len(paths)} paths have events", flush=True)

gitlog = collections.defaultdict(set)
listed = sorted(p for p in paths if p)
for start in range(0, len(listed), 500):
    run = subprocess.run(["git", "--no-optional-locks", "--literal-pathspecs", "-c", "core.quotepath=false", "log", "--all", "--raw", "--no-abbrev", "--no-renames", "--format=", "--", *listed[start:start + 500]], capture_output=True, text=True, cwd=ROOT)
    for line in run.stdout.splitlines():
        if line.startswith(":") and "\t" in line:
            meta, path = line.split("\t", 1)
            gitlog[path].update(meta.split()[2:4])


def blob_id(data):
    return hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest()


def known(path, digest, data):
    found = []
    events = history.get(path, [])
    if any(digest in (e[3], e[4]) for e in events):
        found.append("journal")
    elif os.path.exists(f"{STORE}/blobs/{digest[:2]}/{digest}"):
        found.append("store-blob")
    if data is not None and blob_id(data) in gitlog.get(path, ()):
        found.append("git")
    return found


def classify(path, row):
    events = history.get(path, [])
    head = events[-1] if events else None
    head_ms = int(head[0].split("-")[0]) if head else None
    with open(os.path.join(SAVE, row["saved"]), "rb") as handle:
        data = handle.read()
    row["knownIn"] = known(path, row["m02"]["sha256"], data)
    row["head"] = None if not head else {"hlc": head[0], "origin": head[1], "operation": head[2], "sha256": head[3]}
    if row["knownIn"]:
        return "a"
    if row["hub"] is None and not events and path not in gitlog:
        return "d"
    hub_ms = head_ms or (row["hub"] or {}).get("mtimeMs") or 0
    return "b" if row["hub"] is not None and row["m02"]["mtimeMs"] > hub_ms else "c"


for path, row in differing.items():
    row["class"] = classify(path, row)

manifest_lost = []
rounds = {r["round"]: r for r in lost}
unknown = []
for r in lost:
    path, digest = r.get("path"), r.get("sha256")
    events = history.get(path, [])
    if any(digest in (e[3], e[4]) for e in events) or os.path.exists(f"{STORE}/blobs/{str(digest)[:2]}/{digest}"):
        continue
    unknown.append(r)
queue = [r["round"] for r in unknown if r.get("bytes", 0) <= LIMIT]
while queue:
    batch, queue = queue[:100], queue[100:]
    result = mesh("lost", {"op": "read", "rounds": batch})
    queue = result.get("rest", []) + queue
    for row in result["rows"]:
        if row.get("error"):
            continue
        data = base64.b64decode(row["base64"])
        meta = rounds[row.get("round") or row["path"].split("/")[-2]]
        saved = keep(f"_lost/{meta['round']}/{meta['name']}", data)
        manifest_lost.append({**meta, "sha256Saved": sha(data), "saved": saved, "knownInGit": blob_id(data) in gitlog.get(meta["path"], ()), "hub": hub(meta["path"])})

hubonly = []
for path, row in sorted(rows.items()):
    if row[1] != "hub-only":
        continue
    mine = hub(path)
    if mine is None:
        continue
    events = history.get(path, [])
    head = events[-1] if events else None
    hubonly.append({"path": path, "hub": mine, "head": None if not head else {"hlc": head[0], "origin": head[1], "operation": head[2], "sha256": head[3]}, "published": bool(head)})

manifest = {"version": 1, "origin": "g1-m02", "takenMs": int(time.time() * 1000), "cutoffMs": CUTOFF, "walk": {"directories": state["listed"], "files": state["files"], "errors": state["errors"]}, "equalAfterRead": same, "differing": [differing[p] for p in sorted(differing)], "notRead": [{"path": p, "reason": why, "m02Bytes": rows[p][3] if p in rows else None, "m02MtimeMs": rows[p][4] if p in rows else None, "hub": hub(p)} for p, why in sorted(refused.items())], "links": [[p, rows[p][2], rows[p][1]] for p in others], "hubOnly": hubonly, "lostRounds": len(lost), "lostUnknown": manifest_lost}
os.makedirs(SAVE, exist_ok=True)
with open(os.path.join(SAVE, "manifest-priority.json" if ONLY else "manifest.json"), "w") as handle:
    json.dump(manifest, handle, ensure_ascii=False, indent=1)
print(collections.Counter(r["class"] for r in differing.values()), "hub-only", len(hubonly), "not read", len(refused), "lost", len(lost), "lost unknown", len(manifest_lost), flush=True)
