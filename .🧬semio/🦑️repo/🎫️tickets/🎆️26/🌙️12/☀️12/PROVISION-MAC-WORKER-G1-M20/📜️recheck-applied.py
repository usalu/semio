"""♻️ Re-checks every applied `take-local` or `merged` row of `🗑️generated/merge-plan.json` with a base chosen from the whole history of its path (not only the newest 60 versions) plus the fleet head at join: the three-way merge is done again over the pre-apply checkout (store blob of the planned sha) and compared with the file on disk now. A difference means the first base was newer than what the local version started from, so the write may have reverted fleet lines. Writes `🗑️generated/recheck.json`."""
import difflib, hashlib, json, os, subprocess, sys, tempfile, zlib

worktree = "/Users/ueli/Documents/semio"
generated = os.path.join(sys.argv[1], "🗑️generated")
store = "/Volumes/semio-store/v1/blobs"
env = dict(os.environ, GIT_OPTIONAL_LOCKS="0")
plan = json.load(open(os.path.join(generated, "merge-plan.json")))
rows = json.load(open(os.path.join(generated, "reconcile.json")))
rows = rows if isinstance(rows, list) else rows["paths"]
source = {row["path"]: row["sources"][0][1] for row in rows if row["verdict"] == "local-work"}
history = {}
for line in open(os.path.join(generated, "merge-history.txt"), encoding="utf-8", errors="surrogateescape"):
    if line.startswith(":"):
        meta, _, path = line.rstrip("\n").partition("\t")
        history.setdefault(path, []).append(meta.split()[3])
cat = subprocess.Popen(["git", "--no-optional-locks", "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, cwd=worktree, env=env)


def blob(oid):
    cat.stdin.write(oid.encode() + b"\n"); cat.stdin.flush()
    header = cat.stdout.readline().split()
    if len(header) < 3: return None
    data = cat.stdout.read(int(header[2])); cat.stdout.read(1)
    return data


def store_blob(digest):
    file = os.path.join(store, digest[:2], digest)
    if not os.path.exists(file): return None
    data = open(file, "rb").read()
    if hashlib.sha256(data).hexdigest() == digest: return data
    try: data = zlib.decompress(data)
    except zlib.error: return None
    return data if hashlib.sha256(data).hexdigest() == digest else None


def distance(a, b):
    left, right = a.decode(errors="replace").splitlines(), b.decode(errors="replace").splitlines()
    return sum(1 for line in difflib.unified_diff(left, right, lineterm="", n=0) if line[:1] in "+-" and line[:3] not in ("+++", "---"))


def merge(local, base, fleet):
    with tempfile.TemporaryDirectory() as directory:
        files = []
        for label, data in (("local", local), ("base", base), ("fleet", fleet)):
            file = os.path.join(directory, label); open(file, "wb").write(data); files.append(file)
        result = subprocess.run(["git", "merge-file", "-p", "--diff3", *files], capture_output=True, env=env)
        return result.stdout, result.returncode != 0


report = []
for row in plan:
    if row["action"] not in ("take-local", "merged"): continue
    path = row["path"]
    local, fleet = open(source[path], "rb").read(), store_blob(row["checkout"])
    target = os.path.join(worktree, path)
    now = open(target, "rb").read() if os.path.isfile(target) else None
    if fleet is None: report.append({"path": path, "verdict": "no-pre-apply-blob"}); continue
    candidates = [data for data in (blob(oid) for oid in dict.fromkeys(history.get(path, []))) if data is not None]
    base = min(candidates, key=lambda data: distance(data, local)) if candidates else fleet
    merged, conflict = merge(local, base, fleet)
    if base == fleet: merged, conflict = local, False
    verdict = "same" if merged == now else "conflict" if conflict else "differs"
    reverted = len([line for line in set(fleet.decode(errors="replace").splitlines()) - set((now or b"").decode(errors="replace").splitlines()) if line.strip()])
    report.append({"path": path, "action": row["action"], "verdict": verdict, "changed_since": now is not None and hashlib.sha256(now).hexdigest() != row["merged"], "removed_fleet_lines": reverted, "candidates": len(candidates)})
json.dump(report, open(os.path.join(generated, "recheck.json"), "w"), ensure_ascii=False, indent=1)
from collections import Counter
print(Counter((item.get("action"), item["verdict"]) for item in report))
for item in report:
    if item["verdict"] != "same": print(item["verdict"], item.get("removed_fleet_lines"), item["path"][-100:])
