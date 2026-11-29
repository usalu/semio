"""📋️ The clusters of `where.ts` or `look.ts` outputs in one line each: brief.py <folder> <id> [share] lists per scale and view every cluster whose worst distance is above `share` (default 0.7) of the limit, with its place, side, shapes and solids."""
import glob, os, re, sys
folder, name, share = sys.argv[1], sys.argv[2], float(sys.argv[3]) if len(sys.argv) > 3 else 0.7
texts = []
for path in sorted(glob.glob(os.path.join(folder, f"{name}-*-*.txt")) + glob.glob(os.path.join(folder, f"guard-{name}.txt"))):
    texts.append(open(path).read())
scale = view = None
for text in texts:
    lines = text.splitlines()
    for i, line in enumerate(lines):
        m = re.match(r"^(?:== |\S+ )1:(\d+) (elevation|front|plan): largest distance ([\d.]+) mm", line)
        if m: scale, view = int(m.group(1)), m.group(2); print(f"-- 1:{scale} {view} {m.group(3)} mm"); continue
        m = re.match(r"^#(\d+) (\d+) cells, worst ([\d.]+) mm at \(([-\d.]+), ([-\d.]+)\) on the (\w+) boundary \((\d+) drawn, (\d+) volume", line)
        if m and scale and float(m.group(3)) >= share * 15 * scale / 50:
            cut = lambda s: "; ".join(s.split(": ", 1)[1].split("; ")[:4])
            print(f"   #{m.group(1)} {m.group(3)}mm ({m.group(4)},{m.group(5)}) {m.group(6)} {m.group(7)}d/{m.group(8)}v | {cut(lines[i+1])} || {cut(lines[i+2])}")
