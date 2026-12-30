import sys, time
import engine, problems, iso, design_grid3d as d

for e in d.ALL:
    problem, tiles = problems.grid3d_problem(d.document(e))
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
    faces = []
    by = {t["id"]: t for t in e["tiles"]}
    for i, p in enumerate(result):
        t = by[tiles[p]]
        x, y, z = i % e["width"], i // e["width"] % e["height"], i // (e["width"] * e["height"])
        origin = (sum(e["sizes_x"][:x]), sum(e["sizes_y"][:y]), sum(e["sizes_z"][:z]))
        size = (e["sizes_x"][x], e["sizes_y"][y], e["sizes_z"][z])
        for k in range(0, len(t["indices"]), 3):
            corners = [[origin[a] + t["positions"][3 * j + a] * size[a] for a in range(3)] for j in t["indices"][k : k + 3]]
            faces.append((corners, t["color"]))
    iso.view(f"{sys.argv[1]}/{e['id']}.png", faces)
    print(e["id"], "tiles", len(tiles), "rules", len(e["rules"]), "cells", len(problem["arcs"]), "solved", solved, "clean", clean, "worst", worst, "ms", ms)
