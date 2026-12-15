"""⏳ Finds applied merges that reverted fleet lines the local version never saw, and re-merges them over the version it actually started from. Every line of a path gets the time of the first commit that holds it (lines only the pre-apply checkout holds count as newer than every commit). The local version has seen the newest commit time among its known lines; a fleet line that the applied write removed and that is newer than that was never seen, so its removal is staleness, not a local edit. Such rows are merged again with the newest commit at or before that time as base (`--apply` writes a clean result only while the file still holds the applied bytes; a conflict is laid out under `🗑️generated/stale/<nn>/` like the conflict kits). Writes `🗑️generated/staleness.json`."""
import hashlib, json, os, subprocess, sys, tempfile, zlib

worktree = "/Users/ueli/Documents/semio"
generated = os.path.join(sys.argv[1], "🗑️generated")
apply = "--apply" in sys.argv
env = dict(os.environ, GIT_OPTIONAL_LOCKS="0")
plan = json.load(open(os.path.join(generated, "merge-plan.json")))
rows = json.load(open(os.path.join(generated, "reconcile.json")))
rows = rows if isinstance(rows, list) else rows["paths"]
source = {row["path"]: row["sources"][0][1] for row in rows if row["verdict"] == "local-work"}
history, when = {}, 0
for line in open(os.path.join(generated, "merge-history.txt"), encoding="utf-8", errors="surrogateescape"):
    if line.startswith(":"):
        meta, _, path = line.rstrip("\n").partition("\t")
        oid = meta.split()[3]
        if set(oid) != {"0"}: history.setdefault(path, []).append((when, oid))
    elif "\t" in line: when = int(line.split("\t")[1])
cat = subprocess.Popen(["git", "--no-optional-locks", "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, cwd=worktree, env=env)


def blob(oid):
    cat.stdin.write(oid.encode() + b"\n"); cat.stdin.flush()
    header = cat.stdout.readline().split()
    if len(header) < 3: return None
    data = cat.stdout.read(int(header[2])); cat.stdout.read(1)
    return data


def store_blob(digest):
    file = f"/Volumes/semio-store/v1/blobs/{digest[:2]}/{digest}"
    data = open(file, "rb").read()
    return data if hashlib.sha256(data).hexdigest() == digest else zlib.decompress(data)


def merge(local, base, fleet):
    with tempfile.TemporaryDirectory() as directory:
        files = []
        for label, data in (("local", local), ("base", base), ("fleet", fleet)):
            file = os.path.join(directory, label); open(file, "wb").write(data); files.append(file)
        result = subprocess.run(["git", "merge-file", "-p", "--diff3", "-L", "local", "-L", "base", "-L", "fleet", *files], capture_output=True, env=env)
        return result.stdout, result.returncode != 0


def lines(data): return [line for line in data.decode(errors="replace").splitlines() if line.strip()]


report, kits = [], 0
for row in plan:
    if row["action"] not in ("take-local", "merged"): continue
    path = row["path"]
    target = os.path.join(worktree, path)
    local, fleet = open(source[path], "rb").read(), store_blob(row["checkout"])
    now = open(target, "rb").read() if os.path.isfile(target) else b""
    versions = sorted({oid: at for at, oid in history.get(path, [])}.items(), key=lambda item: item[1])
    intro, contents = {}, []
    for oid, at in versions:
        data = blob(oid)
        if data is None: continue
        contents.append((at, data))
        for line in lines(data): intro.setdefault(line, at)
    newest = float("inf")
    seen = max((intro[line] for line in lines(local) if line in intro), default=None)
    if seen is None: continue
    removed = set(lines(fleet)) - set(lines(now))
    stale = sorted(line for line in removed if intro.get(line, newest) > seen)
    if not stale: continue
    base = [data for at, data in contents if at <= seen][-1]
    merged, conflict = merge(local, base, fleet)
    item = {"path": path, "stale_lines": len(stale), "sample": [line.strip()[:160] for line in stale[:3]], "conflict": conflict, "current_is_applied": hashlib.sha256(now).hexdigest() == row["merged"]}
    if apply and item["current_is_applied"]:
        if conflict:
            kits += 1
            folder = os.path.join(generated, "stale", f"{kits:02d}"); os.makedirs(folder, exist_ok=True)
            for name, data in (("local", local), ("base", base), ("fleet", fleet), ("applied", now), ("diff3", merged), ("path.txt", path.encode() + b"\n")): open(os.path.join(folder, name), "wb").write(data)
            item["kit"] = folder
        else:
            temp = target + ".reconcile-tmp"; open(temp, "wb").write(merged); os.chmod(temp, os.stat(target).st_mode); os.replace(temp, target); item["rewritten"] = True
    report.append(item)
json.dump(report, open(os.path.join(generated, "staleness.json"), "w"), ensure_ascii=False, indent=1)
print("stale rows", len(report), "conflicts", sum(item["conflict"] for item in report), "not-applied-anymore", sum(not item["current_is_applied"] for item in report))
for item in report: print(item["stale_lines"], "C" if item["conflict"] else "-", item["path"][-100:])
