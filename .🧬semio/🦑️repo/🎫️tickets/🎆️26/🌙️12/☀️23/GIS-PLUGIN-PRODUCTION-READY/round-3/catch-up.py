"""🔄️ Catches a lagging replica up below the given folders: adds files missing here and refreshes files that are unedited here (equal to HEAD) when at least four other machines hold the same bytes; an added file needs three. A file last written before <since> (epoch seconds, start of the local work) counts as delivered, not edited, when four machines agree. Replaced files are kept below <report.json>.kept. Usage (repository root): python3 -I catch-up.py <report.json> <--apply|--list> <since> <folder>…"""
import base64, collections, hashlib, json, os, shutil, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

LISTED, READ = (("g1-m16", "g1-m02"), ("g1-m14", "g1-m08")), ("g1-m02", "g1-m03", "g1-m08", "g1-m14", "g1-m16")
SKIPPED = {"node_modules", "target", ".cache", ".git", "🗑️generated", "🤖️generated", ".DS_Store", "__pycache__"}


def call(origin, verb, request):
    for _ in range(3):
        try:
            answer = subprocess.run(["repo", "fleet", "mesh", "call", origin, verb, "--input=-", "--json"], input=json.dumps(request, ensure_ascii=False), capture_output=True, text=True, timeout=170)
        except subprocess.TimeoutExpired:
            continue
        for line in answer.stdout.splitlines():
            if line.startswith("{"):
                reply = json.loads(line)
                if reply.get("ok"):
                    return reply["result"]
    return None


def listing(job):
    origin, batch = job
    return batch, call(origin, "listing", {"dirs": batch})


def tree(origins, folders):
    files, level, calls = {}, list(folders), 0
    with ThreadPoolExecutor(6) as pool:
        while level:
            batches = [level[index:index + 150] for index in range(0, len(level), 150)]
            level = []
            for batch, result in pool.map(listing, [(origins[index % len(origins)], batch) for index, batch in enumerate(batches)]):
                calls += 1
                if result is None:
                    print("no answer for", batch[0], flush=True)
                    continue
                level.extend(result.get("rest", []))
                for row in result["rows"]:
                    for name, kind, size, changed in row.get("entries", []):
                        path = f"{row['dir']}/{name}"
                        if name in SKIPPED:
                            continue
                        if kind == "d":
                            level.append(path)
                        elif kind == "f":
                            files[path] = (size, changed)
            print(origins[0], calls, "calls", len(files), "files", len(level), "folders waiting", flush=True)
    return files


def unedited(path):
    head = subprocess.run(["git", "show", f"HEAD:{path}"], capture_output=True)
    return head.returncode == 0 and head.stdout == open(path, "rb").read()


if __name__ == "__main__":
    report, mode, since, folders = sys.argv[1], sys.argv[2], float(sys.argv[3]), sys.argv[4:]
    with ThreadPoolExecutor(2) as pool:
        first, second = pool.map(lambda origins: tree(origins, folders), LISTED)
    candidates = []
    for path in first.keys() | second.keys():
        sizes, newest = {tree[path][0] for tree in (first, second) if path in tree}, max(tree[path][1] for tree in (first, second) if path in tree)
        if not os.path.lexists(path):
            candidates.append(path)
        elif os.path.isfile(path) and not os.path.islink(path):
            here = os.stat(path)
            if sizes != {here.st_size} and (here.st_mtime < since or here.st_mtime * 1000 < newest and unedited(path)):
                candidates.append(path)
    print(len(first), len(second), "files listed,", len(candidates), "candidates", flush=True)
    votes, bodies = collections.defaultdict(collections.Counter), {}
    batches = [candidates[index:index + 25] for index in range(0, len(candidates), 25)]
    with ThreadPoolExecutor(5) as pool:
        for result in pool.map(lambda job: call(job[0], "read", {"paths": job[1]}), [(origin, batch) for batch in batches for origin in READ]):
            for row in (result or {}).get("rows", []):
                if "base64" in row:
                    body = base64.b64decode(row["base64"])
                    if hashlib.sha256(body).hexdigest() == row["sha256"]:
                        votes[row["path"]][row["sha256"]] += 1
                        bodies[row["sha256"]] = body
    rows = []
    for path in sorted(candidates):
        digest, count = (votes[path].most_common(1) or [("", 0)])[0]
        fresh = not os.path.lexists(path)
        if not fresh and digest == hashlib.sha256(open(path, "rb").read()).hexdigest():
            continue
        agreed = fresh and count >= 3 or not fresh and count >= 4 and (os.stat(path).st_mtime < since or unedited(path))
        if agreed and mode == "--apply":
            os.makedirs(os.path.dirname(path), exist_ok=True)
            temporary = f"{path}.catch-up"
            with open(temporary, "xb") as target:
                target.write(bodies[digest])
            if fresh:
                os.link(temporary, path)
                os.remove(temporary)
            else:
                kept = os.path.join(f"{report}.kept", path)
                os.makedirs(os.path.dirname(kept), exist_ok=True)
                shutil.copy2(path, kept)
                os.chmod(temporary, os.stat(path).st_mode)
                os.replace(temporary, path)
        rows.append({"path": path, "added": fresh, "votes": count, "taken": agreed})
    json.dump(rows, open(report, "w"), ensure_ascii=False, indent=1)
    print(sum(row["taken"] and row["added"] for row in rows), "added,", sum(row["taken"] and not row["added"] for row in rows), "refreshed,", sum(not row["taken"] for row in rows), "left")
