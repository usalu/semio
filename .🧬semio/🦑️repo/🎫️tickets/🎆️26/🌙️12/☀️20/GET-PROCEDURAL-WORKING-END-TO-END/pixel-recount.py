"""🧮️ Recounts the slider case sets of the evening by their end screenshots (2D: outline box fits the value; 3D: column pixels present): `pixel-recount.py`."""
import glob, json, os, re, subprocess, sys

exec(open("pill-drawn.py").read().split("for path in sys.argv[1:]:")[0].split('"""', 2)[2])
g = "🗑️generated/graft"
for listing in sorted(glob.glob(f"{g}/s7-*2d-*.jsonl") + glob.glob(f"{g}/s56-*2d-*.jsonl")):
    good, total, seen = 0, 0, []
    for line in open(listing):
        run = json.loads(line)
        shot = listing[:-6] + f"-{run['run']}.png"
        if not os.path.exists(shot):
            continue
        value, xs, ys = run.get("last") or 0, [], []
        for y, pixels, bpp in rows(shot):
            if y < 140:
                continue
            for x in range(800, 1430):
                r, g_, b = pixels[x * bpp:x * bpp + 3]
                if r + g_ + b < 62 or (abs(r - 128) < 10 and abs(g_ - 128) < 10 and abs(b - 128) < 10):
                    xs.append(x), ys.append(y)
        box = (max(xs) - min(xs) + 1, max(ys) - min(ys) + 1) if xs else None
        fits = bool(box) and box[1] > 4 and abs(box[0] / box[1] * 11 - 1 - value) <= max(2.5, value * 0.12) and bool(run.get("changed"))
        total += 1
        good += fits
        seen.append("1" if fits else "0")
    print(os.path.basename(listing), f"{good}/{total}", "".join(seen))
