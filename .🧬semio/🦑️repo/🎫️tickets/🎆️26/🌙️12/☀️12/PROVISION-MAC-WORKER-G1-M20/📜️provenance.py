"""🔎 Judges where every `local-work` version of `🗑️generated/reconcile.json` comes from: the lines it holds that no committed version of its path, the fleet head at join or the checkout holds (novel), the lines it lacks that the checkout holds, and the modification time of its source. A version without novel lines is a recombination of known states (a garbage-collected intermediate fleet state), not unpublished local work. Writes `🗑️generated/provenance.json`."""
import json, os, subprocess, sys, time, zlib, hashlib

worktree = "/Users/ueli/Documents/semio"
ticket = sys.argv[1]
generated = os.path.join(ticket, "🗑️generated")
env = dict(os.environ, GIT_OPTIONAL_LOCKS="0")
rows = json.load(open(os.path.join(generated, "reconcile.json")))
rows = rows if isinstance(rows, list) else rows["paths"]
history = {}
for line in open(os.path.join(generated, "merge-history.txt"), encoding="utf-8", errors="surrogateescape"):
    if not line.startswith(":"): continue
    meta, _, path = line.rstrip("\n").partition("\t")
    history.setdefault(path, []).append(meta.split()[3])
cat = subprocess.Popen(["git", "--no-optional-locks", "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, cwd=worktree, env=env)


def blob(oid):
    cat.stdin.write(oid.encode() + b"\n"); cat.stdin.flush()
    header = cat.stdout.readline().split()
    if len(header) < 3: return b""
    data = cat.stdout.read(int(header[2])); cat.stdout.read(1)
    return data


def lines(data): return set(data.decode(errors="replace").splitlines())


out = []
for row in rows:
    if row["verdict"] != "local-work": continue
    path, source = row["path"], row["sources"][0][1]
    local = open(source, "rb").read()
    known = set()
    for oid in dict.fromkeys(history.get(path, [])[:200]):
        if set(oid) != {"0"}: known |= lines(blob(oid))
    target = os.path.join(worktree, path)
    current = open(target, "rb").read() if os.path.isfile(target) else b""
    known |= lines(current)
    mine = lines(local)
    novel = sorted(line for line in mine - known if line.strip())
    out.append({"path": path, "source": source, "mtime": time.strftime("%Y-%m-%d %H:%M", time.localtime(os.stat(source).st_mtime)), "novel": len(novel), "missing": len([line for line in lines(current) - mine if line.strip()]), "sample": novel[:3]})
json.dump(out, open(os.path.join(generated, "provenance.json"), "w"), ensure_ascii=False, indent=1)
print("local-work", len(out), "without novel lines", sum(1 for item in out if item["novel"] == 0))
by_day = {}
for item in out: by_day.setdefault(item["mtime"][:10], [0, 0]); by_day[item["mtime"][:10]][item["novel"] > 0] += 1
for day in sorted(by_day): print(day, "recombination", by_day[day][0], "novel", by_day[day][1])
