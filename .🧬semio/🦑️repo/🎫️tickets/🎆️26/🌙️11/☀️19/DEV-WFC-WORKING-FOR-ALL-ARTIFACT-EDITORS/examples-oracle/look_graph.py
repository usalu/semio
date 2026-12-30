import math, sys, time
import engine, problems, render, iso, design_graph as d

for e, kind in ((d.ISLAND, "wfc2d"), (d.KEEP, "wfc3d")):
    problem, slots, tiles = problems.graph_problem(d.document(e), kind)
    clean = solved = worst = 0
    start = time.time()
    seeds = int(sys.argv[2])
    for seed in range(seeds):
        result, b = engine.solve(seed=seed, limit=300, **problem)
        solved += result is not None
        clean += result is not None and b == 0
        worst = max(worst, b)
    ms = round((time.time() - start) * 1000 / seeds)
    result, b = engine.solve(seed=e["seed"], limit=3000, **problem)
    by = {t["id"]: t for t in e["tiles"]}
    if kind == "wfc2d":
        s = 30
        x0 = min(sl["x"] for sl in e["slots"]); y0 = min(sl["y"] for sl in e["slots"])
        canvas = render.Canvas(int((max(sl["x"] for sl in e["slots"]) - x0 + 2) * s), int((max(sl["y"] for sl in e["slots"]) - y0 + 2.31) * s))
        for sl, p in zip(e["slots"], result):
            shapes = []
            for mark in by[tiles[p]]["marks"]:
                c = d.ISLAND_INKS[mark[1]]
                if mark[0] == "fill": shapes.append((mark[2], c, None, 0, True))
                elif mark[0] == "line": shapes.append((mark[3], None, c, mark[2], False))
                else: shapes.append(([(mark[2] + mark[4] * math.cos(k / 16 * math.tau), mark[3] + mark[4] * math.sin(k / 16 * math.tau)) for k in range(16)], c, None, 0, True))
            render.paths(canvas, (sl["x"] - x0) * s, (sl["y"] - y0) * s, sl["width"] * s, sl["height"] * s, shapes)
        canvas.save(f"{sys.argv[1]}/{e['id']}.png")
    else:
        faces = []
        for sl, p in zip(e["slots"], result):
            t = by[tiles[p]]
            for k in range(0, len(t["indices"]), 3):
                corners = [(sl["x"] + t["positions"][3 * j] * sl["width"], sl["z"] + t["positions"][3 * j + 2] * sl["depth"], sl["y"] + t["positions"][3 * j + 1] * sl["height"]) for j in t["indices"][k : k + 3]]
                # y/z swap mirrors the winding
                faces.append(([corners[0], corners[2], corners[1]], t["color"]))
        iso.view(f"{sys.argv[1]}/{e['id']}.png", [([(7 - c[0], c[1], 7 - c[2]) for c in f], col) for f, col in faces])
    print(e["id"], "tiles", len(tiles), "rules", len(e["rules"]), "slots", len(slots), "edges", len(e["edges"]), "solved", solved, "clean", clean, "worst", worst, "ms", ms)
