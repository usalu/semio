"""Read only: how far the recorded peaks of one crate differ between compiler profiles."""
import collections, glob, os, re, statistics

home = os.path.expanduser("~")
folders = sorted(set(glob.glob(home + "/.l/3f08/x/*/m/u/c") + glob.glob(home + "/.l/3f08/x/*/m/*/u/c")))
print("folders", folders)
rows, count, examples = collections.defaultdict(dict), 0, []
for folder in folders:
    for entry in os.scandir(folder):
        if not entry.name.endswith(".peak"):
            continue
        count += 1
        with open(entry.path, errors="replace") as handle:
            text = handle.read(200)
        if len(examples) < 3:
            examples.append((entry.name, text[:90]))
        found = [int(value) for value in re.findall(r":\s*(\d+)", text)]
        if not found:
            continue
        key = entry.name[:-5]
        parts = re.match(r"[0-9a-f]{10}_(.+)$", key)
        rows[parts[1] if parts else key][key] = max(found)
print("files", count, "crates", len(rows), examples)
values = [value for row in rows.values() for value in row.values()]
if values:
    middle = statistics.median(values)
    scale = 1
    bins = collections.Counter()
    for value in values:
        size = value / scale
        bins["<512" if size < 512 else "512-1024" if size < 1024 else "1-2G" if size < 2048 else "2-3G" if size < 3072 else "3-6G" if size < 6144 else ">6G"] += 1
    print("distribution MB", dict(bins))
    ratios = sorted(max(row.values()) / max(1, min(row.values())) for row in rows.values() if len(row) > 1)
    if ratios:
        print("crates with several profiles", len(ratios), "largest/smallest p50 p90 p99 max", [round(ratios[int((len(ratios) - 1) * q)], 2) for q in (0.5, 0.9, 0.99, 1)])
    risky = [(key, round(max(row.values()) / scale), round(min(row.values()) / scale)) for key, row in rows.items() if len(row) > 1 and min(row.values()) / scale < 1024 and max(row.values()) / scale > 2458]
    print("a small value beside one above 2458 MB", len(risky), sorted(risky, key=lambda item: -item[1])[:6])
