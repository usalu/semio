"""📏️ The distance checks of the silhouette guard from the files `guard.sh` wrote, counted in sixteenths of a millimetre so a printed 11.3 mm of 15 is the 11.25 mm it is: margins.py <folder> [share] lists per asset every distance check above `share` (default 0.75) of its limit (twice the smallest feature: 15, 30, 60, 150 mm) and prints the largest share per asset; a printed value within 0.05 mm of the share is counted as on it."""
import glob, os, re, sys
folder, share = sys.argv[1], float(sys.argv[2]) if len(sys.argv) > 2 else 0.75
over = 0
for path in sorted(glob.glob(os.path.join(folder, "guard-*.txt"))):
    name, worst, tight = os.path.basename(path)[6:-4], 0.0, []
    for line in open(path):
        m = re.match(r"^(\S+) 1:(\d+) bbox (.*?)  (elevation .*)$", line)
        if not m: continue
        limit = 15 * int(m.group(2)) / 50
        for view, iou, mm in re.findall(r"(elevation|front|plan) ([\d.]+)!?/([\d.]+)mm", m.group(4)):
            used = (float(mm) - 0.05) / limit
            worst = max(worst, used)
            if used > share: tight.append(f"1:{m.group(2)} {view} {mm} mm of {limit:g} ({float(mm) / limit:.0%})")
    over += bool(tight)
    print(f"{name}: largest {worst:.0%}" + ("; ABOVE: " + "; ".join(tight) if tight else ""))
print(f"{over} assets with a distance check above {share:.0%}")
