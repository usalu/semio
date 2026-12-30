#!/usr/bin/python3 -I
"""🧮️ Files of one commit that still hold the older bytes it brought back: what the newer blob before it had and today lacks: neighbour.py <commit> <out>."""
import collections, json, os, re, subprocess, sys

commit, out = sys.argv[1], sys.argv[2]
os.makedirs(out, exist_ok=True)

def git(*arguments, data=None):
    return subprocess.run(["git", "-c", "core.quotepath=off", *arguments], input=data, stdout=subprocess.PIPE, check=True).stdout

raw = git("log", "-1", "--raw", "--no-renames", "--no-abbrev", "--format=", commit).decode().split("\n")
changed = {line.split("\t")[1]: line.split()[2:4] for line in raw if line.startswith(":") and line.split()[4] == "M" and not line.split("\t")[1].startswith(".🧬semio/")}
history = collections.defaultdict(list)
stamp = None
for line in git("log", "--reverse", "--first-parent", "--no-renames", "--raw", "--no-abbrev", "--format=@%h %cd", "--date=format:%m-%d", commit + "~1").decode().split("\n"):
    if line.startswith("@"): stamp = line[1:]
    elif line.startswith(":"):
        path = line.split("\t")[1]
        if path in changed: history[path].append((line.split()[3], stamp))
present = [path for path in changed if os.path.isfile(path)]
hashes = dict(zip(present, git("hash-object", "--stdin-paths", data="\n".join(present).encode()).decode().split()))
cat = subprocess.Popen(["git", "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)

def text(blob):
    cat.stdin.write(f"{blob}\n".encode()); cat.stdin.flush()
    header = cat.stdout.readline().split()
    body = cat.stdout.read(int(header[2]) + 1)[:-1] if len(header) == 3 else b""
    return "" if b"\0" in body[:4000] or len(body) > 3_000_000 else body.decode("utf-8", "replace")

def squeeze(value): return re.sub(r"[\s,;]+", "", value)

GENERATED = re.compile(r"🤖️generated|/generated/|🗑️generated|\.lock$|-lock\.|\.snap$|\.svg$|🕸️graph/📸️|\.min\.")
rows, counts = [], collections.Counter()
for path, (before, restored) in changed.items():
    older = [blob for blob, _ in history[path]]
    if restored not in older: continue
    counts["returned"] += 1
    if hashes.get(path) != restored: counts["changed since"] += 1; continue
    counts["still those bytes"] += 1
    first = older.index(restored)
    newer = [(blob, when) for blob, when in history[path][first + 1:] if blob != restored]
    if not newer: counts["no newer blob"] += 1; continue
    lost, when = newer[-1]
    if GENERATED.search(path): counts["generated"] += 1; continue
    good, old = text(lost), text(restored)
    if squeeze(good) == squeeze(old): counts["formatting only"] += 1; continue
    difference = collections.Counter(line.strip() for line in good.split("\n")) - collections.Counter(line.strip() for line in old.split("\n"))
    lines = sorted(line for line in difference.elements() if len(line) >= 25 and not line.startswith(("//", "#", "*", "/*", "import ", "use ")))
    if not lines: counts["nothing significant"] += 1; continue
    rows.append({"path": path, "good": lost, "lossy": restored, "when": when, "older": older, "dropped": lines, "kind": "exact"})
json.dump(rows, open(f"{out}/neighbour.json", "w"), ensure_ascii=False)
json.dump({row["path"]: row for row in rows}, open(f"{out}/suspicious.json", "w"), ensure_ascii=False)
print(dict(counts), "to judge:", len(rows))
