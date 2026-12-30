"""🧊️ Rebuilds the frozen tree of 22 December 15:26:17 outside every cleaned folder: live files, and for files changed since then the version of that moment.
usage: norm-frozen-rebuild.py <older copy of 13:11> [--write]"""
import collections, ctypes, glob, hashlib, json, os, shutil, subprocess, sys, time

LIVE = "/Users/ueli/Documents/semio"; NEW = os.path.expanduser("~/norm-frozen"); OLD = sys.argv[1]
FREEZE, COPY, COMMIT, PATCHED = (time.mktime(time.strptime("2026-12-22 " + t, "%Y-%m-%d %H:%M:%S")) * 1000 for t in ("15:26:17", "13:11:00", "16:01:17", "13:10:30"))
NORM = "✏️s/🔌️plugins/📕️norm/"
os.chdir(LIVE)
sets = collections.defaultdict(list)
for line in open(".cache/f/sets/ledger.jsonl", errors="replace"):
    try: row = json.loads(line)
    except ValueError: continue
    if row.get("event") == "set-applying":
        for file in row.get("files") or []: sets[file.get("path")].append(row.get("atMs") or int(str(row["id"]).split("-")[0]))
lost = collections.defaultdict(list)
for path in glob.glob(".cache/f/lost/*/.lost.json"):
    row = json.load(open(path)); lost[row["path"]].append((int(path.split("/")[-2].split("-")[0]), os.path.join(os.path.dirname(path), row["name"])))
git = ["git", "ls-files", "-z"]
listed = b"".join(subprocess.run(git + extra, capture_output=True, check=True).stdout for extra in ([], ["-o", "--exclude-standard"]))
ignored = subprocess.run(git + ["-o", "-i", "--exclude-standard", "--", "🧰️framework", "✏️s", "🌎️hub"], capture_output=True, check=True).stdout
listed += b"".join(n + b"\0" for n in ignored.split(b"\0") if ("/🤖️generated/".encode() in n or n.endswith(b".rs")) and b"node_modules" not in n and b"/target/" not in n)
live = {n for n in listed.decode().split("\0") if n and not n.startswith((".🧬semio/🦑️repo/🎫️tickets/", ".cache/"))}
tree = {}
for row in subprocess.run(["git", "ls-tree", "-r", "-z", "HEAD"], capture_output=True, check=True).stdout.decode().split("\0"):
    if row: meta, name = row.split("\t", 1); tree[name] = meta.split()[2]
source, kinds, unsure = {}, collections.Counter(), []
for name in live | {n for n in tree if n.startswith(("🧰️framework", "✏️s", "🌎️hub", "Cargo"))}:
    if name.startswith(".🧬semio/🦑️repo/🎫️tickets/"): continue
    here = os.path.isfile(name); at = sets.get(name, []); newest = max([os.path.getmtime(name) * 1000 if here else 0] + at)
    if name.startswith(NORM) or here and newest <= FREEZE: kind = "live"
    else:
        first = min([t for t, _ in lost.get(name, []) if t >= FREEZE], default=None)
        between = [t for t in at if COPY < t <= FREEZE]
        if first and not any(FREEZE < t < first - 60000 for t in at): kind = "lost"
        elif not between and os.path.isfile(os.path.join(OLD, name)) and os.path.getmtime(os.path.join(OLD, name)) * 1000 < PATCHED: kind = "copy"
        elif name in tree and not any(FREEZE < t <= COMMIT for t in at): kind = "commit"
        elif name in tree: kind = "commit?"; unsure.append(name)
        elif not here: continue
        else: kinds["later"] += 1; continue
    if kind == "live" and not here: continue
    kinds[kind] += 1; source[name] = (kind, first if kind == "lost" else None)
print(dict(kinds)); print("unsure", len(unsure), collections.Counter("/".join(n.split("/")[:4]) for n in unsure).most_common(12))
json.dump({n: k for n, (k, _) in source.items() if k != "live"}, open(os.environ["TMPDIR"] + "/kinds.json", "w"))
json.dump(unsure, open(os.environ["TMPDIR"] + "/unsure.json", "w"))
if "--write" not in sys.argv: sys.exit()
if os.path.lexists(NEW) or os.path.lexists(NEW + ".new"): sys.exit("target exists or another rebuild is writing: " + NEW)
os.mkdir(NEW + ".new")
clone = ctypes.CDLL(None, use_errno=True).clonefile
batch = subprocess.Popen(["git", "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
for name, (kind, first) in source.items():
    target = os.path.join(NEW + ".new", name); os.makedirs(os.path.dirname(target), exist_ok=True)
    if kind.startswith("commit"):
        batch.stdin.write((tree[name] + "\n").encode()); batch.stdin.flush(); size = int(batch.stdout.readline().split()[2]); data = batch.stdout.read(size); batch.stdout.read(1)
        open(target, "wb").write(data); continue
    origin = os.path.join(LIVE, name) if kind in ("live", "new") else os.path.join(OLD, name) if kind == "copy" else os.path.join(LIVE, next(p for t, p in lost[name] if t == first))
    if clone(origin.encode(), target.encode(), 1) != 0 and os.path.lexists(origin): sys.exit("clone failed: " + name)
open(NEW + ".new/.frozen-at", "w").write("2026-12-22T15:26:17 rebuilt=" + time.strftime("%T") + " " + json.dumps(kinds) + "\n")
os.rename(NEW + ".new", NEW); print("written", NEW)
