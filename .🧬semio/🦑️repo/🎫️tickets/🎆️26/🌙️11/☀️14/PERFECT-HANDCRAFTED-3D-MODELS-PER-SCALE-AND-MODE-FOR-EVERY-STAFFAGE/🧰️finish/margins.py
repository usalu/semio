"""📊️ The margins of the silhouette guard from the files `guard.sh` wrote: margins.py <folder> [share] lists every check (largest boundary distance, IoU, bounding box) that uses more than `share` (default 0.95) of its limit, and counts per asset. Limits of `🧊️catalog-silhouette`: distance twice the smallest feature (15, 30, 60, 150 mm), IoU 0.92 (its room is counted from 1), bounding box one smallest feature."""
import glob, os, re, sys
folder, share = sys.argv[1], float(sys.argv[2]) if len(sys.argv) > 2 else 0.95
tight, assets, missing = [], 0, []
for path in sorted(glob.glob(os.path.join(folder, "guard-*.txt"))):
    name = os.path.basename(path)[6:-4]
    text = open(path).read()
    if "three-views sweep" not in text: missing.append(name); continue
    assets += 1
    for line in text.splitlines():
        m = re.match(r"^(\S+) 1:(\d+) bbox (.*?)  (elevation .*)$", line)
        if not m: continue
        scale = int(m.group(2)); feature = 7.5 * scale / 50
        for axis, pair in zip("whd", m.group(3).split()):
            b, d = pair.rstrip("!").split("/")
            used = abs(float(b) - float(d)) * 1000 / feature
            if used > share: tight.append((name, scale, f"box {axis}", f"{float(b):.4f}/{d}", used))
        for view, iou, mm in re.findall(r"(elevation|front|plan) ([\d.]+)!?/([\d.]+)mm", m.group(4)):
            used = float(mm) / (2 * feature)
            if used > share: tight.append((name, scale, f"{view} distance", f"{mm} mm of {2 * feature:g}", used))
            used = (1 - float(iou)) / 0.08
            if used > share: tight.append((name, scale, f"{view} IoU", iou, used))
names = sorted({t[0] for t in tight})
print(f"{assets} assets measured, {len(missing)} without a result {missing}; {len(tight)} checks of {len(names)} assets use more than {share:.0%} of their limit")
for name in names:
    print(name + ": " + "; ".join(f"1:{s} {what} {value} ({used:.0%})" for n, s, what, value, used in tight if n == name))
