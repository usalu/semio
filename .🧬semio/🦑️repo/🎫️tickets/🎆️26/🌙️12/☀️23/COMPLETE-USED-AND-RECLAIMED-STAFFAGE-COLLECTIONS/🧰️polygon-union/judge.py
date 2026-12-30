import json, os, sys, time, glob
import numpy as np, shapely
from shapely.geometry import Polygon, LineString

GRID = 1e-7
LIMIT = 1.05 * GRID

def solid(r):
    if len(r) < 3: return False
    a = np.asarray(r); b = np.roll(a, -1, 0)
    area = abs(np.sum(a[:, 0] * b[:, 1] - b[:, 0] * a[:, 1])) / 2
    per = np.hypot(*(b - a).T).sum()
    return area > 0 and 2 * area / per >= 1e-6

def segments_of(truth):
    out, area = [], 0.0
    stack = [truth]
    while stack:
        g = stack.pop()
        if g.is_empty: continue
        if hasattr(g, "geoms"): stack.extend(g.geoms); continue
        if g.geom_type == "Polygon":
            rings = [g.exterior] + [h for h in g.interiors if 2 * Polygon(h).area / h.length >= 2 * GRID]
            area += Polygon(rings[0], rings[1:]).area
            for ring in rings:
                c = np.asarray(ring.coords); out.append(np.stack([c[:-1], c[1:]], 1))
        elif g.length > 0:
            c = np.asarray(g.coords); out.append(np.stack([c[:-1], c[1:]], 1))
    return (np.concatenate(out) if out else np.zeros((0, 2, 2))), area

def samples(seg):
    d = seg[:, 1] - seg[:, 0]
    n = np.clip(np.ceil(np.hypot(*d.T) / 2e-3), 4, 64).astype(int)
    index = np.repeat(np.arange(len(seg)), n)
    t = (np.arange(n.sum()) - np.repeat(np.cumsum(n) - n, n)) / n[index]
    return seg[index, 0] + d[index] * t[:, None]

def farthest(a, b):
    if len(a) == 0: return 0.0
    if len(b) == 0: return float("inf")
    tree = shapely.STRtree(shapely.linestrings(b))
    _, d = tree.query_nearest(shapely.points(samples(a)), return_distance=True, all_matches=False)
    return float(d.max())

def judge(record):
    inputs = [r for r in record["input"] if solid(r)]
    result = record["new"]
    truth = shapely.union_all([shapely.make_valid(Polygon(r)) for r in inputs]) if inputs else Polygon()
    t, truth_area = segments_of(truth)
    arrays = [np.asarray(r) for r in result]
    r = np.concatenate([np.stack([a, np.roll(a, -1, 0)], 1) for a in arrays]) if arrays else np.zeros((0, 2, 2))
    area = sum(float(np.sum(a[:, 0] * np.roll(a[:, 1], -1) - np.roll(a[:, 0], -1) * a[:, 1])) / 2 for a in arrays)
    slack = GRID * sum(float(np.hypot(*(np.roll(np.asarray(x), -1, 0) - np.asarray(x)).T).sum()) for x in inputs)
    d = max(farthest(r, t), farthest(t, r))
    extent = 0.0
    if len(r) and len(t):
        extent = float(np.abs(np.concatenate([r.reshape(-1, 2).min(0) - t.reshape(-1, 2).min(0), r.reshape(-1, 2).max(0) - t.reshape(-1, 2).max(0)])).max())
    slow = False
    if d > LIMIT:
        slow = True
        region = Polygon()
        for ring in result: region = region.symmetric_difference(shapely.make_valid(Polygon(ring)).buffer(0))
        mine = shapely.union_all([region] + [LineString(s) for s in r])
        theirs = shapely.union_all([truth] + [LineString(s) for s in t])
        d = max(float(shapely.distance(shapely.points(samples(r)), theirs).max()), float(shapely.distance(shapely.points(samples(t)), mine).max()))
    return d, abs(area - truth_area), slack, extent, slow

def main(queue, tag):
    stats = {"inputs": 0, "slow": 0, "beyond": 0, "errors": 0, "max_um": 0.0, "max_area": 0.0, "max_area_over_slack": 0.0, "max_extent_um": 0.0}
    fails = open(f"{queue}/../fails_{tag}.jsonl", "w")
    while True:
        claimed = None
        for f in sorted(glob.glob(queue + "/*.jsonl")):
            done = f[:-6] + "." + tag
            try: os.rename(f, done); claimed = done; break
            except FileNotFoundError: pass
        if claimed is None:
            if os.path.exists(queue + "/all.end") and not glob.glob(queue + "/*.jsonl"): break
            time.sleep(1); continue
        for line in open(claimed):
            rec = json.loads(line)
            stats["inputs"] += 1
            if isinstance(rec["new"], str):
                stats["errors"] += 1; fails.write(line); fails.flush(); continue
            d, area, slack, extent, slow = judge(rec)
            stats["slow"] += slow
            bad = d > LIMIT or area > slack + 1e-12 or extent > LIMIT
            stats["max_um"] = max(stats["max_um"], d * 1e6); stats["max_area"] = max(stats["max_area"], area); stats["max_extent_um"] = max(stats["max_extent_um"], extent * 1e6)
            if slack > 0: stats["max_area_over_slack"] = max(stats["max_area_over_slack"], area / slack)
            if bad:
                stats["beyond"] += 1
                if stats["beyond"] <= 300: rec["judged"] = [d, area, slack, extent]; fails.write(json.dumps(rec) + "\n"); fails.flush()
        open(claimed, "w").close()
        print(json.dumps(stats), flush=True)
    print("TOTAL", json.dumps(stats), flush=True)

if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
