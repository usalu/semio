#!/usr/bin/python3 -I
"""🕰️ Which commits put files back to blobs they had carried before (git reading only)."""
import collections, json, subprocess, sys

GOOD, LOSSY = "53df9fd9c7c", "95907161be5"
OUT = sys.argv[1]

def stream(*arguments):
    process = subprocess.Popen(["git", "-c", "core.quotepath=off", *arguments], stdout=subprocess.PIPE, text=True, encoding="utf-8", errors="replace")
    yield from process.stdout
    if process.wait(): raise SystemExit(f"git {arguments[0]} failed")

commits, seen, per_commit = [], collections.defaultdict(list), {}
good_seen, commit = None, None
for line in stream("log", "--reverse", "--first-parent", "--no-renames", "--raw", "--no-abbrev", "--format=C %h %cd", "--date=format:%m-%d %H:%M", "HEAD"):
    if line.startswith("C "):
        commit = line.split()[1]
        commits.append(line[2:].strip())
        per_commit[commit] = collections.Counter()
        continue
    if not line.startswith(":"): continue
    meta, path = line.rstrip("\n").split("\t", 1)
    _, _, old, new, status = meta[1:].split()
    if path.startswith(".🧬semio/"): continue
    history = seen[path]
    if status == "D":
        per_commit[commit]["deleted"] += 1
        history.append((commit, None))
        continue
    per_commit[commit]["changed" if status == "M" else "added"] += 1
    if any(blob == new for _, blob in history[:-1] if blob) and (not history or history[-1][1] != new):
        per_commit[commit]["reverted"] += 1
    history.append((commit, new))

interesting = {}
for row in commits:
    name = row.split()[0]
    counts = per_commit[name]
    if counts["reverted"] >= 10 or counts["deleted"] >= 100: interesting[row] = dict(counts)
json.dump({"commits": interesting}, open(f"{OUT}/neighbours.json", "w"), ensure_ascii=False, indent=1)
short = {row.split()[0][:11] for row in commits}
order = {row.split()[0]: index for index, row in enumerate(commits)}
lossy = next(name for name in order if LOSSY.startswith(name) or name.startswith(LOSSY))
files = {}
for path, history in seen.items():
    at = [index for index, (name, _) in enumerate(history) if name == lossy]
    if not at or at[0] == 0: continue
    index = at[0]
    blobs = [blob for _, blob in history[:index] if blob]
    if not blobs: continue
    files[path] = {"good": history[index - 1][1], "lossy": history[index][1], "older": list(dict.fromkeys(blobs[:-1]))[-40:]}
json.dump(files, open(f"{OUT}/files.json", "w"), ensure_ascii=False)
print(len(commits), "commits;", len(files), "files the commit changed or deleted that existed before")
for row, counts in interesting.items(): print(row, counts)
