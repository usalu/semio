import sys, time
import engine, bitmap, render, design_bitmap as d

for example in d.ALL if len(sys.argv) < 4 else [e for e in d.ALL if e["id"] == sys.argv[3]]:
    problem, patterns = bitmap.problem(example["index"], example["width"], example["height"], example["n"], example["symmetry"], example.get("periodic_input", True), example["periodic"], None if example["ground"] is None else example["order"].index(example["ground"]))
    clean = solved = worst = 0
    start = time.time()
    seeds = int(sys.argv[2])
    for seed in range(seeds):
        result, backtracks = engine.solve(seed=seed, limit=200, **problem)
        solved += result is not None
        clean += result is not None and backtracks == 0
        worst = max(worst, backtracks)
    ms = round((time.time() - start) * 1000 / max(seeds, 1))
    result, b = engine.solve(seed=example["seed"], limit=2000, **problem)
    scale = 10
    iw, ih = len(example["rows"][0]), len(example["rows"])
    canvas = render.Canvas((iw + 2 + example["width"]) * scale, max(ih, example["height"]) * scale)
    colors = example["colors"]
    for y, row in enumerate(example["rows"]):
        for x, c in enumerate(row):
            canvas.polygon([(x * scale, y * scale), ((x + 1) * scale, y * scale), ((x + 1) * scale, (y + 1) * scale), (x * scale, (y + 1) * scale)], colors[c])
    if result:
        for i, p in enumerate(result):
            x, y = i % example["width"] + iw + 2, i // example["width"]
            canvas.polygon([(x * scale, y * scale), ((x + 1) * scale, y * scale), ((x + 1) * scale, (y + 1) * scale), (x * scale, (y + 1) * scale)], colors[example["order"][patterns[p][0][0]]])
    canvas.save(f"{sys.argv[1]}/{example['id']}.png")
    print(example["id"], "patterns", len(patterns), "solved", solved, "clean", clean, "worst", worst, "ms", ms, "seed", b, result is not None)
