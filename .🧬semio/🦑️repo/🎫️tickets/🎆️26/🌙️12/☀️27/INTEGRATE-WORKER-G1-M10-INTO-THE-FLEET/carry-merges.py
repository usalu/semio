"""🚚️ Carries finished resolutions of an earlier merge folder over to a newer classification: unchanged clashes are reused, a moved head or a moved local file is merged onto the finished resolution, new clashes keep their fresh verdict. Usage: carry-merges.py <old folder> <new folder>."""
import collections, json, os, shutil, subprocess, sys
old, new = sys.argv[1:3]
at = lambda folder, kind, path: os.path.join(folder, kind, path)
before = {row["path"]: row for row in map(json.loads, open(os.path.join(old, "verdicts.jsonl")))}
count = collections.Counter()
for row in map(json.loads, open(os.path.join(new, "verdicts.jsonl"))):
    path, goal = row["path"], at(new, "merged", row["path"])
    was, done = before.get(path), at(old, "merged", path)
    if was is None or not os.path.exists(done):
        count["new " + row["verdict"]] += 1
        if row["verdict"] in ("conflict", "binary", "base-missing", "head-missing", "local-moved"): print("OPEN", row["verdict"], path)
        continue
    os.makedirs(os.path.dirname(goal), exist_ok=True); shutil.copyfile(done, goal)
    for side in ("head", "local"):
        if was[side] == row[side]: continue
        run = subprocess.run(["git", "merge-file", "-p", "--diff3", goal, at(old, side, path), at(new, side, path)], capture_output=True)
        open(goal, "wb").write(run.stdout); count[f"moved {side}"] += 1
        if run.returncode: print("OPEN", f"{side} moved", run.returncode, path)
    count["reused"] += 1
print(dict(count))
