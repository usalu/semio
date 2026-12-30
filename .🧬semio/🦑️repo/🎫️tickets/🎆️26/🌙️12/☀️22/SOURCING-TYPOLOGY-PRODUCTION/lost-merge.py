"""🔀️ Merges the versions the replica rolled back into the live files, into a staging folder: `python3 lost-merge.py <lost.json> <history.json> <stage>`.
Base = the store or git version before the kept one that is most like it; ours = live; theirs = kept. Writes `plan.json` with a verdict per path; changes nothing else."""
import collections, difflib, json, os, subprocess, sys, tempfile, threading
from concurrent.futures import ThreadPoolExecutor
root, blobs = "/Users/ueli/Documents/semio", "/Volumes/semio-store/v1/blobs"
lost, history, stage = json.load(open(sys.argv[1])), json.load(open(sys.argv[2])), sys.argv[3]
since = float(sys.argv[4]) if len(sys.argv) > 4 else 1798336800.0
commits = ["0787ec953e7", "b6a1f16bd51", "e44eaeaa8e4", "bcf017ebf0b"]
def blob(sha):
    for path in (f"{blobs}/{sha[:2]}/{sha}", f"{blobs}/{sha[:2]}/{sha[2:]}"):
        if os.path.isfile(path): return open(path, "rb").read()
reader = subprocess.Popen(["git", "cat-file", "--batch"], cwd=root, stdin=subprocess.PIPE, stdout=subprocess.PIPE)
gate = threading.Lock()
def committed(commit, path):
    with gate:
        reader.stdin.write(f"{commit}:{path}\n".encode()); reader.stdin.flush()
        head = reader.stdout.readline().split()
        if head[-1:] == [b"missing"] or len(head) < 3 or head[1] != b"blob": return None
        body = reader.stdout.read(int(head[2])); reader.stdout.read(1)
        return body
def like(a, b):
    left, right = collections.Counter(a.splitlines()), collections.Counter(b.splitlines())
    return 2 * sum((left & right).values()) / max(1, sum(left.values()) + sum(right.values()))
plan = {}
def merge(path, row):
    kept = [version for version in row["versions"] if version["kept"] > since]
    if not kept: return
    newest = max(kept, key=lambda version: version["mtime"])
    theirs = open(newest["file"], "rb").read()
    live = f"{root}/{path}"
    ours = open(live, "rb").read() if os.path.isfile(live) else None
    item = plan[path] = {"kept": newest["file"], "mtime": newest["mtime"], "live": row["live"] and row["live"]["mtime"]}
    if ours == theirs: item["verdict"] = "same"; return
    moment = f"{int(newest['mtime'] * 1000):013d}"
    puts = [event for event in history.get(path, []) if event["operation"] == "put" and event["sha256"] and event["hlc"][:13] < moment]
    synced = [event["sha256"] for event in puts if event["hlc"][:13] < "1797829200000"]
    shas = list(dict.fromkeys(synced[-2:] + [event["sha256"] for event in puts[-2:]]))
    candidates = {sha: blob(sha) for sha in shas} | {commit: committed(commit, path) for commit in commits}
    if theirs in candidates.values() and ours is not None:
        item["verdict"] = "published-before"; return
    candidates = {name: body for name, body in candidates.items() if body is not None}
    if b"\0" in theirs[:8000]: item["verdict"] = "binary"; result = theirs
    elif ours is None: item["verdict"] = "gone-live"; result = theirs
    elif not candidates: item["verdict"] = "no-base"; result = theirs
    else:
        name, base = max(candidates.items(), key=lambda pair: like(pair[1], theirs))
        item["base"], item["likeness"] = name, round(like(base, theirs), 4)
        if base == ours: item["verdict"], result = "kept-only", theirs
        else:
            with tempfile.TemporaryDirectory() as folder:
                for label, body in (("live", ours), ("base", base), ("kept", theirs)): open(f"{folder}/{label}", "wb").write(body)
                run = subprocess.run(["git", "merge-file", "-p", "--diff3", "-L", "live", "-L", "base", "-L", "kept", f"{folder}/live", f"{folder}/base", f"{folder}/kept"], capture_output=True)
            result, item["conflicts"] = run.stdout, run.returncode
            item["verdict"] = "live-has-it" if result == ours else "merged" if run.returncode == 0 else "conflict"
    if item["verdict"] != "live-has-it":
        target = f"{stage}/{path}"
        os.makedirs(os.path.dirname(target), exist_ok=True)
        open(target, "wb").write(result)
with ThreadPoolExecutor(48) as pool:
    for number, _ in enumerate(pool.map(lambda pair: merge(*pair), sorted(lost.items()))):
        if number % 200 == 0: print(number, flush=True)
json.dump(plan, open(f"{stage}/plan.json", "w"), ensure_ascii=False, indent=1)
group = lambda path: "sourcing" if "sourcing" in path else "ticket" if path.startswith(".🧬") else "/".join(path.split("/")[:3])
table = collections.Counter((item["verdict"], group(path)) for path, item in plan.items())
print(collections.Counter(item["verdict"] for item in plan.values()))
for key, count in table.most_common(50): print(count, key)
