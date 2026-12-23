"""🕵️ Lists files published here whose added lines are missing now although a peer published after us. Usage: lost-edits.py [days] [part of a path whose missing lines are printed]"""
import collections, hashlib, json, os, sys, time

root = os.path.abspath(os.path.join(os.path.dirname(__file__), *[".."] * 7))
store = "/Volumes/semio-store/v1"
since = time.time() - float(sys.argv[1] if len(sys.argv) > 1 else 3) * 86400
history = collections.defaultdict(list)
for origin in os.listdir(f"{store}/origins"):
    folder = f"{store}/origins/{origin}/segments"
    if not os.path.isdir(folder):
        continue
    for name in os.listdir(folder):
        if name.startswith("._") or os.path.getmtime(f"{folder}/{name}") < since:
            continue
        for line in open(f"{folder}/{name}", encoding="utf8", errors="ignore"):
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if row.get("operation") == "put" and str(row.get("path")).startswith(("✏️s/", "🧰️framework/")):
                history[row["path"]].append(row)


def lines(digest):
    try:
        return set(open(f"{store}/blobs/{digest[:2]}/{digest}", encoding="utf8").read().splitlines())
    except (OSError, UnicodeDecodeError, TypeError):
        return None


for path, rows in sorted(history.items()):
    rows.sort(key=lambda row: row["hlc"])
    own = [row for row in rows if row["hlc"].endswith("-g1-m21") and int(row["hlc"][:13]) > since * 1000]
    if not own or rows[-1]["hlc"].endswith("-g1-m21") or path.endswith((".lock", ".generated.ts")) or "🤖️generated" in path:
        continue
    added = set()
    for row in own:
        after, before = lines(row["sha256"]), lines(row.get("base")) or set()
        if after is not None and row.get("base"):
            added |= {line for line in after - before if len(line.strip()) > 12}
    last = lines(own[-1]["sha256"])
    if not added or last is None:
        continue
    added &= last
    try:
        now = set(open(f"{root}/{path}", encoding="utf8").read().splitlines())
    except (OSError, UnicodeDecodeError):
        print("ABSENT", path)
        continue
    gone = added - now
    if gone:
        print(f"{len(gone)}/{len(added)}", rows[-1]["hlc"][21:], time.strftime("%d %H:%M", time.localtime(int(rows[-1]["hlc"][:13]) / 1000)), path)
        if len(sys.argv) > 2 and sys.argv[2] in path:
            print(*(f"    {line}" for line in sorted(gone)), sep="\n")
