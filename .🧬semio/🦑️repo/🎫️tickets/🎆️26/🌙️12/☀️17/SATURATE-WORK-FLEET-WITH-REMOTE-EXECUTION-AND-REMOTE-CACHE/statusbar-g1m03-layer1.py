"""Merge layer 1 of the g1-m03 wave into private files: take, three-way merge, or leave out with the reason."""
import collections, difflib, json, os, subprocess, sys, tempfile, time, calendar
out, layer = sys.argv[1], sys.argv[2]
home = os.path.expanduser("~/.local/share/semio")
d = json.load(open(out + "/layer-detail.json"))[layer]; m = json.load(open(out + "/manifest.json"))["files"]
full = {}
for line in open(home + "/unpublished-edits-2026-12-23-full/g1-m03.jsonl"):
    r = json.loads(line); full[r["path"]] = r
limit = calendar.timegm(time.strptime("2026-12-23 13:00", "%Y-%m-%d %H:%M")) * 1000
R = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
others = (R + "🤝️shared-worktree/🌿️git/", R + "🤝️shared-worktree/🔁️replica/", R + "🤝️shared-worktree/🧩️change-group/", R + "📚️library/🏗️build/🚉️land/", R + "📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/")
def git(*a): return subprocess.run(["git", "-c", "core.quotepath=false", *a], capture_output=True, check=True).stdout
crates = json.load(open(out + "/layers.json"))["crates"]
own = {c for c, v in crates.items() for p in v["files"] if p in d["files"]}
# every module folder of any differing crate, so a file belongs to its innermost crate
folders = {c.split("/📦️packages/")[0] + "/": c for c in crates}
def owner(p):
    best = max((f for f in folders if p.startswith(f)), key=len, default=None)
    return folders.get(best)
names = dict(d["files"])
for p in full:
    if p not in names and owner(p) in own and p not in {x for v in crates.values() for x in v["files"]}: names[p] = "unnamed"
history = collections.defaultdict(list)
for line in git("log", "--no-renames", "--raw", "--no-abbrev", "--format=commit %H").decode().splitlines():
    if line.startswith(":"):
        meta, path = line.split("\t", 1); new, status = meta.split()[3], meta.split()[4]
        if path in names and status != "D" and new not in history[path]: history[path].append(new)
def theirs_of(p):
    for base in (os.path.join(out, "tree"), home + "/unpublished-edits-2026-12-23-full/g1-m03"):
        q = os.path.join(base, p)
        if os.path.isfile(q):
            stamp = m[p]["mtimeMs"] if base.endswith("tree") and p in m else (full[p]["mtime"] if p in full else 0)
            return open(q, "rb").read(), stamp if stamp > 1e11 else stamp * 1000
    return None, 0
def lines(b): return b.decode("utf-8", "replace").splitlines()
def distance(a, b):
    s = difflib.SequenceMatcher(None, a, b, autojunk=False)
    return len(a) + len(b) - 2 * sum(x.size for x in s.get_matching_blocks())
blobs = {}
def blob(h):
    if h not in blobs: blobs[h] = git("cat-file", "blob", h)
    return blobs[h]
stage = home + "/g1m03-layer" + layer + "-merge"
rows = {}
for p in sorted(names):
    theirs, stamp = theirs_of(p)
    if theirs is None: rows[p] = ["out", "not copied yet"]; continue
    if p.startswith(others): rows[p] = ["out", "other session's area"]; continue
    ours = open(p, "rb").read() if os.path.isfile(p) else None
    if ours == theirs: continue
    if stamp >= limit: rows[p] = ["out", "changed on g1-m03 since 14:00, ask the author"]; continue
    if ours is None:
        if p in history: rows[p] = ["out", "deleted or moved on live"]; continue
        merged, kind = theirs, "new"
    else:
        hs = history.get(p, [])[:10]
        if any(blob(h) == theirs for h in hs): rows[p] = ["out", "g1-m03 has an older committed version"]; continue
        if not hs: rows[p] = ["out", "no committed base, merge by hand"]; continue
        base = min((blob(h) for h in hs), key=lambda b: (distance(lines(b), lines(theirs)), b != ours))
        if base == ours: merged, kind = theirs, "taken"
        else:
            with tempfile.TemporaryDirectory() as t:
                for n, c in (("ours", ours), ("base", base), ("theirs", theirs)): open(os.path.join(t, n), "wb").write(c)
                r = subprocess.run(["git", "merge-file", "-p", "--diff3", "-L", "live", "-L", "base", "-L", "g1-m03", "ours", "base", "theirs"], cwd=t, capture_output=True)
            merged, kind = r.stdout, "merged" if r.returncode == 0 else "conflict"
            if kind == "merged" and merged == ours: rows[p] = ["out", "live already holds it"]; continue
    rows[p] = [kind, names[p]]
    q = os.path.join(stage, "conflicts" if kind == "conflict" else "tree", p)
    os.makedirs(os.path.dirname(q), exist_ok=True); open(q, "wb").write(merged)
json.dump(rows, open(stage + "/decisions.json", "w"), ensure_ascii=False, indent=1)
print(collections.Counter((v[0], v[1] if v[0] == "out" else "") for v in rows.values()))
for p, v in rows.items():
    if v[0] in ("conflict", "merged"): print(v[0], p.split("🔨️modules/", 1)[-1])
