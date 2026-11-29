"""🔦️ The clusters of the `where.ts` outputs of a folder in one line each: brief.py <folder> <id> prints per view its largest distance and share of the limit when above 75 %, and every cluster with its side, place, nearest shapes and solids."""
import glob, os, re, sys
folder, name = sys.argv[1], sys.argv[2]
for scale in (50, 100, 200, 500):
    for view in ("elevation", "front", "plan"):
        path = os.path.join(folder, f"{name}-{scale}-{view}.txt")
        if not os.path.exists(path): continue
        lines = open(path).read().splitlines()
        m = re.match(r".*largest distance ([\d.]+) mm against ([\d.]+) mm", lines[0]) if lines else None
        if not m: print(f"1:{scale} {view}: ?? {lines[:1]}"); continue
        used = float(m[1]) / (float(m[2]) / 0.75)
        if used <= 0.75: continue
        print(f"1:{scale} {view}: {m[1]} mm, {used:.0%}")
        for i, line in enumerate(lines):
            c = re.match(r"#(\d+) (\d+) cells, worst ([\d.]+) mm at \(([-\d.]+), ([-\d.]+)\) on the (\w+) boundary \((\d+) drawn, (\d+) volume", line)
            if not c: continue
            shapes = "; ".join(lines[i + 1].split("shapes: ")[1].split("; ")[:4])
            solids = "; ".join(lines[i + 2].split("solids: ")[1].split("; ")[:4])
            print(f"   #{c[1]} {c[3]}mm {c[6]} d{c[7]}/v{c[8]} @({c[4]},{c[5]}) | {shapes} | {solids}")
