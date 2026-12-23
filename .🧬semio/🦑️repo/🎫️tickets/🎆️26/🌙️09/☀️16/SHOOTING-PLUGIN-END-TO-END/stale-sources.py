"""🕰️ Lists source files whose bytes here equal an older fleet version of the same path although a newer one is published. Usage: stale-sources.py [json output]"""
import collections, hashlib, json, os, sys, time

root = os.path.abspath(os.path.join(os.path.dirname(__file__), *[".."] * 7))
store = "/Volumes/semio-store/v1"
history = collections.defaultdict(list)
for origin in os.listdir(f"{store}/origins"):
    folder = f"{store}/origins/{origin}/segments"
    if not os.path.isdir(folder):
        continue
    for name in os.listdir(folder):
        if name.startswith("._") or os.path.getmtime(f"{folder}/{name}") < time.time() - 5 * 86400:
            continue
        for line in open(f"{folder}/{name}", encoding="utf8", errors="ignore"):
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if row.get("hlc") and str(row.get("path")).startswith(("✏️s/", "🧰️framework/")):
                history[row["path"]].append(row)
rows, counts = [], collections.Counter()
for path, puts in history.items():
    puts.sort(key=lambda row: row["hlc"])
    head = puts[-1]
    if int(head["hlc"][:13]) < (time.time() - 2 * 86400) * 1000 or not os.path.isfile(f"{root}/{path}"):
        continue
    here = hashlib.sha256(open(f"{root}/{path}", "rb").read()).hexdigest()
    if head["operation"] == "delete":
        counts["deleted in the fleet, still here"] += 1
        continue
    if here == head["sha256"]:
        counts["current"] += 1
        continue
    known = [row for row in puts if row.get("sha256") == here]
    bases = {row.get("base") for row in puts}
    kind = "outdated fleet version" if known or here in bases else "edited here"
    counts[kind] += 1
    rows.append({"kind": kind, "path": path, "here": here, "head": head, "own": bool(known) and known[-1]["hlc"].endswith("g1-m21")})
print(dict(counts))
for kind in ("outdated fleet version", "edited here"):
    group = collections.Counter("/".join(row["path"].split("/")[:5])[:90] for row in rows if row["kind"] == kind)
    print(kind, group.most_common(14))
print("own content overtaken:", *[row["path"][-110:] for row in rows if row["own"]], sep="\n")
if len(sys.argv) > 1:
    json.dump(rows, open(sys.argv[1], "w"), ensure_ascii=False)
