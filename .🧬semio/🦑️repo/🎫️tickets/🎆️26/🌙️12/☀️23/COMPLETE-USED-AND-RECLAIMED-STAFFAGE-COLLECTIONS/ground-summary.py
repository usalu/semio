"""📉 Summarises a `ground.ts --all` listing: the final line, the states per scale and clip with a solid under the limit, and the deepest state of each."""
import re, sys, collections
worst = collections.defaultdict(lambda: (0.0, "", 0))
last = ""
for line in open(sys.argv[1], encoding="utf-8"):
    m = re.match(r"(1:\d+) (pose|clip) (\S+?)(?: t=(\S+))?: (.*)", line)
    if not m:
        last = line.strip() or last
        continue
    scale, kind, name, t, rest = m.groups()
    rest = rest.removeprefix("lowest ")
    first = rest.split(", ")[0]
    sid, y = first.rsplit(" ", 1)
    key = (scale, kind, name if kind == "clip" else "*")
    w = worst[key]
    worst[key] = (min(w[0], float(y)), f"{name} t={t} {sid}" if float(y) < w[0] else w[1], w[2] + (float(y) < -float(sys.argv[2])))
for key, (y, at, n) in worst.items():
    if y < -0.45:
        print(*key, f"lowest {y} mm at {at}; {n} states under {sys.argv[2]} mm")
print(last)
