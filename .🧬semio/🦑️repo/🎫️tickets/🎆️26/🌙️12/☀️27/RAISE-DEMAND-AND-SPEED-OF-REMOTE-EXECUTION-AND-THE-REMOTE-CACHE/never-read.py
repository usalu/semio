"""🗑️ Which results the fleet's cache stores and nobody ever asks for: dropped entries by reason, origin and age, live entries by kind, crate and size of content. Read only. Usage, from the checkout root on the hub: python3 -I never-read.py"""
import collections, json, os, statistics, time

RETENTION = ".cache/b/p/m/fleet/cache-server/v1/.retention/"
STORE = os.path.expanduser("~/.cache/semio/cas/v1/o")
SLACK = 5000
GIB = 2**30


def share(part, whole):
    return f"{100 * part / whole:.0f} %" if whole else "-"


def drops():
    rows = []
    for name in ("evictions.jsonl.1", "evictions.jsonl"):
        with open(RETENTION + name, errors="replace") as handle:
            for line in handle:
                if '"kind":"drop"' in line:
                    try:
                        rows.append(json.loads(line))
                    except ValueError:
                        pass
    if not rows:
        return
    first, last = min(row["atMs"] for row in rows), max(row["atMs"] for row in rows)
    unknown = [row for row in rows if row.get("ageMs") is None or row.get("lastReadMs") is None]
    print("without an age, left out below:", len(unknown), dict(collections.Counter(row["reason"] for row in unknown)))
    rows = [row for row in rows if row.get("ageMs") is not None and row.get("lastReadMs") is not None]
    never = [row for row in rows if row["lastReadMs"] >= row["ageMs"] - SLACK]
    print(f"DROPPED {len(rows)} in {(last - first) / 3.6e6:.1f} h; never read {len(never)} = {share(len(never), len(rows))}")
    print(" by reason", {reason: (count, share(sum(row["reason"] == reason for row in never), count)) for reason, count in collections.Counter(row["reason"] for row in rows).most_common()})
    origins = collections.Counter(row.get("origin") for row in rows)
    lost = collections.Counter(row.get("origin") for row in never)
    print(" by origin (dropped, never read)", [(origin, count, share(lost[origin], count)) for origin, count in origins.most_common(12)])
    read = sorted((row["ageMs"] - row["lastReadMs"]) / 6e4 for row in rows if row["lastReadMs"] < row["ageMs"] - SLACK)
    if read:
        print(" of the read ones, last read after (min) p50 p75 p90", [round(read[int(len(read) * q)]) for q in (0.5, 0.75, 0.9)])
    ages = sorted(row["ageMs"] / 6e4 for row in never)
    print(" age of the never read at the drop (min) p10 p50 p90", [round(ages[int(len(ages) * q)]) for q in (0.1, 0.5, 0.9)])


def live():
    sizes = {}
    for shard in os.scandir(STORE):
        if len(shard.name) == 2:
            for entry in os.scandir(shard.path):
                sizes[shard.name + entry.name] = entry.stat(follow_symlinks=False).st_size
    total, users, rows = collections.Counter(), collections.Counter(), []
    with open(RETENTION + "index.snapshot.jsonl", errors="replace") as handle:
        saved = json.loads(handle.readline())["savedAt"]
        for line in handle:
            try:
                key, size, read, meta = json.loads(line)[:4]
            except (ValueError, TypeError):
                continue
            rows.append((read, meta))
            users.update(set(meta.get("refs") or []))
    now = time.time() * 1000
    groups = collections.defaultdict(lambda: [0, 0, 0.0, 0.0])
    bands = collections.defaultdict(lambda: [0, 0, 0.0, 0.0])
    for read, meta in rows:
        declaration, stored = meta.get("declaration") or {}, meta.get("storedAt", 0)
        if now - stored < 2 * 3.6e6:
            continue
        unused = read <= stored + SLACK
        size = sum(sizes.get(digest, 0) / users[digest] for digest in set(meta.get("refs") or []))
        band = "<1 MB" if size < 1e6 else "1-10 MB" if size < 1e7 else "10-50 MB" if size < 5e7 else ">50 MB"
        for table, name in ((groups, declaration.get("kind", "no declaration")), (bands, band)):
            row = table[name]
            row[0] += 1
            row[1] += unused
            row[2] += size
            row[3] += size * unused
    print(f"LIVE index of {time.strftime('%d. %H:%M', time.localtime(saved / 1000))}, {len(rows)} entries; below only those stored more than 2 h ago")
    for title, table in (("kind", groups), ("size of its content", bands)):
        print(" by", title)
        for name, (count, unused, size, dead) in sorted(table.items(), key=lambda item: -item[1][2]):
            print(f"   {name:18} entries {count:6}  never read {share(unused, count):>5}  content {size / GIB:6.2f} GiB  never read {dead / GIB:6.2f} GiB = {share(dead, size)}")


os.chdir("/Users/ueli/Documents/semio")
drops()
live()
