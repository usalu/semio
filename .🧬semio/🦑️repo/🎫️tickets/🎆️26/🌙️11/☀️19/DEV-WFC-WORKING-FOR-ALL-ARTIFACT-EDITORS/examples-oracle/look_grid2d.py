import sys, time
import engine, problems, render, design_grid2d as d

for example in d.ALL:
    doc = d.document(example)
    problem, tiles = problems.grid2d_problem(doc)
    clean = solved = worst = 0
    start = time.time()
    for seed in range(int(sys.argv[2])):
        result, backtracks = engine.solve(seed=seed, **problem)
        solved += result is not None
        clean += result is not None and backtracks == 0
        worst = max(worst, backtracks)
    size = 40
    result, b = engine.solve(seed=example["seed"], **problem)
    canvas = render.Canvas(example["width"] * size, example["height"] * size)
    for i, p in enumerate(result):
        tile = next(t for t in example["tiles"] if t["id"] == tiles[p])
        render.paths(canvas, (i % example["width"]) * size, (i // example["width"]) * size, size, size, d.shapes(example, tile))
    canvas.save(f"{sys.argv[1]}/{example['id']}.png")
    print(example["id"], "tiles", len(tiles), "rules", len(doc["rules"]), "solved", solved, "clean", clean, "worst", worst, "ms", round((time.time() - start) * 1000 / int(sys.argv[2])))
