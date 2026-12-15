"""🧬 Plans (and with `--apply` performs) the three-way merge of every `local-work` version and every pending pre-join delete against the synced checkout.

A version without novel lines (`📜️provenance.py`) is contained in what the fleet already holds and keeps the fleet. For a version L the base B is the known ancestor closest to L: a blob of the path in HEAD's history or the fleet head at join (`fleet-manifest.tsv`). F is the checkout now. B == F takes L, L's changes already in F keep F, otherwise `git merge-file --diff3` merges; conflicts are left for review in `🗑️generated/merge/`. `--apply` writes only results whose checkout still hashes to the planned F, so a fleet edit that landed meanwhile is never overwritten.
"""
import difflib, hashlib, json, os, subprocess, sys, zlib

worktree = "/Users/ueli/Documents/semio"
ticket = sys.argv[1]
apply = "--apply" in sys.argv
generated = os.path.join(ticket, "🗑️generated")
staging = os.path.join(generated, "merge")
git_env = dict(os.environ, GIT_OPTIONAL_LOCKS="0")
lockfiles = ("Cargo.lock", "bun.lock", "package-lock.json", "pnpm-lock.yaml")


def git(*args, data=None):
    return subprocess.run(["git", "--no-optional-locks", "-c", "core.quotePath=false", *args], input=data, capture_output=True, cwd=worktree, env=git_env)


def read(file):
    with open(file, "rb") as handle: return handle.read()


def sha(data): return hashlib.sha256(data).hexdigest()


def git_blob(blob):
    result = git("cat-file", "blob", blob)
    return result.stdout if result.returncode == 0 else None


def store_blob(digest):
    file = f"/Volumes/semio-store/v1/blobs/{digest[:2]}/{digest}"
    if not os.path.exists(file): return None
    raw = read(file)
    if sha(raw) == digest: return raw
    try: data = zlib.decompress(raw)
    except zlib.error: return None
    return data if sha(data) == digest else None


def distance(a, b):
    left, right = a.decode("utf-8", "replace").splitlines(), b.decode("utf-8", "replace").splitlines()
    return sum(1 for line in difflib.unified_diff(left, right, n=0, lineterm="") if line[:1] in "+-" and not line.startswith(("+++", "---")))


newest = {}
for row in json.load(open(os.path.join(generated, "reconcile.json"))):
    if row["verdict"] == "local-work":
        row["mtime"] = max(os.stat(source[1]).st_mtime for source in row["sources"])
        if row["path"] not in newest or row["mtime"] > newest[row["path"]]["mtime"]: newest[row["path"]] = row
    elif row["verdict"] == "delete-pending": newest.setdefault(row["path"], row)
rows = list(newest.values())
history = {}
for line in open(os.path.join(generated, "merge-history.txt"), encoding="utf-8", errors="surrogateescape"):
    if line.startswith(":"):
        meta, path = line.rstrip("\n").split("\t", 1)
        new = meta.split()[3]
        if set(new) != {"0"}: history.setdefault(path, []).append(new)
fleet_at_join = {}
wanted = {row["path"] for row in rows if row["verdict"] in ("local-work", "delete-pending")}
for line in open(os.path.join(generated, "fleet-manifest.tsv")):
    hexpath, hlc, kind, digest = (line.rstrip("\n").split("\t") + [""])[:4]
    path = bytes.fromhex(hexpath).decode("utf-8", "surrogateescape")
    if path in wanted: fleet_at_join[path] = (kind, digest)

provenance = {item["path"]: item for item in json.load(open(os.path.join(generated, "provenance.json")))}
plan = []
for row in rows:
    path = row["path"]
    if row["verdict"] not in ("local-work", "delete-pending"): continue
    target = os.path.join(worktree, path)
    current = read(target) if os.path.isfile(target) else None
    candidates = []
    for blob in dict.fromkeys(history.get(path, [])[:60]):
        data = git_blob(blob)
        if data is not None: candidates.append(("git:" + blob[:12], data))
    kind, digest = fleet_at_join.get(path, ("none", ""))
    if kind == "put" and digest:
        data = store_blob(digest)
        if data is not None: candidates.append(("fleet@join:" + digest[:12], data))
    entry = {"path": path, "checkout": sha(current) if current is not None else None}
    if row["verdict"] == "delete-pending":
        head = candidates[0][1] if candidates else None
        entry.update(kind="delete", action="delete" if current is not None and head is not None and sha(current) == sha(head) else "keep-fleet" if current is not None else "nothing", base=candidates[0][0] if candidates else None)
        plan.append(entry); continue
    local = read(row["sources"][0][1])
    entry["local"] = row["sha256"]
    if path in provenance and provenance[path]["novel"] == 0 and os.path.basename(path) not in lockfiles:
        entry.update(kind="file", action="contained"); plan.append(entry); continue
    if os.path.basename(path) in lockfiles:
        entry.update(kind="lockfile", action="regenerate"); plan.append(entry); continue
    if current is None:
        entry.update(kind="file", action="review-fleet-absent"); plan.append(entry); continue
    if not candidates:
        entry.update(kind="file", action="review-no-base"); plan.append(entry); continue
    name, base = min(candidates, key=lambda candidate: distance(candidate[1], local))
    entry["base"] = name
    if sha(base) == sha(current): merged, action = local, "take-local"
    elif sha(base) == sha(local): merged, action = current, "keep-fleet"
    else:
        directory = os.path.join(generated, "merge-tmp"); os.makedirs(directory, exist_ok=True)
        files = []
        for label, data in (("local", local), ("base", base), ("fleet", current)):
            file = os.path.join(directory, label); open(file, "wb").write(data); files.append(file)
        result = git("merge-file", "-p", "--diff3", "-L", "local", "-L", "base", "-L", "fleet", *files)
        merged = result.stdout
        action = "merged" if result.returncode == 0 else "conflict"
        if merged == current: action = "keep-fleet"
    entry.update(kind="file", action=action, merged=sha(merged))
    if action in ("take-local", "merged", "conflict"):
        out = os.path.join(staging, path); os.makedirs(os.path.dirname(out), exist_ok=True); open(out, "wb").write(merged)
    plan.append(entry)

json.dump(plan, open(os.path.join(generated, "merge-plan.json"), "w"), ensure_ascii=False, indent=1)
counts = {}
for entry in plan: counts[(entry["kind"], entry["action"])] = counts.get((entry["kind"], entry["action"]), 0) + 1
for key in sorted(counts): print(*key, counts[key])

if apply:
    written = skipped = deleted = 0
    for entry in plan:
        target = os.path.join(worktree, entry["path"])
        now = sha(read(target)) if os.path.isfile(target) else None
        if now != entry["checkout"]: skipped += 1; print("moved", entry["path"]); continue
        if entry["action"] in ("take-local", "merged"):
            data = read(os.path.join(staging, entry["path"]))
            temp = target + ".reconcile-tmp"; open(temp, "wb").write(data); os.chmod(temp, os.stat(target).st_mode); os.replace(temp, target); written += 1
        elif entry["kind"] == "delete" and entry["action"] == "delete":
            os.remove(target); deleted += 1
    print("written", written, "deleted", deleted, "skipped", skipped)
