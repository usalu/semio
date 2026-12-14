"""⚖️ The guard of two folders of `guard.sh` side by side: iou.py <before folder> <after folder> [id…] prints per asset every view whose IoU fell (by more than 0.00005) with both values, and the lowest IoU before and after; `--all` prints every asset."""
import glob, os, re, sys
before, after = sys.argv[1], sys.argv[2]
names = [a for a in sys.argv[3:] if not a.startswith("--")]
def read(path):
    out = {}
    for line in open(path):
        m = re.match(r"^(\S+) 1:(\d+) bbox (.*?)  (elevation .*)$", line)
        if m:
            for view, iou, mm in re.findall(r"(elevation|front|plan) ([\d.]+)!?/([\d.]+)mm", m.group(4)): out[(int(m.group(2)), view)] = (float(iou), float(mm))
    return out
lost = 0
for path in sorted(glob.glob(os.path.join(after, "guard-*.txt"))):
    name = os.path.basename(path)[6:-4]
    if names and name not in names: continue
    old = os.path.join(before, os.path.basename(path))
    if not os.path.exists(old): continue
    a, b = read(old), read(path)
    falls = [f"1:{s} {v} {a[(s, v)][0]:.4f} -> {b[(s, v)][0]:.4f}" for (s, v) in sorted(b) if (s, v) in a and b[(s, v)][0] < a[(s, v)][0] - 0.00005]
    lost += len(falls)
    if falls or "--all" in sys.argv: print(f"{name}: lowest {min(x[0] for x in a.values()):.4f} -> {min(x[0] for x in b.values()):.4f}" + ("; FELL: " + "; ".join(falls) if falls else ""))
print(f"{lost} views with a lower IoU")
