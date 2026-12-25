# Writes the start page pictures of the wfc site: each is a small solve of the tiles and rules of that editor's own example
# (plain wave function collapse here, not the editors' solver). The site declaration names the example per editor and its card
# opens it: once the editors run, overwrite these files with drawings of their own first solutions; nothing else changes. Run from the checkout root: python3 -I <this file>
import base64, glob, math, random, re

SITE = glob.glob("✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site")[0]


def example(artifact, name):
    return glob.glob(f"✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/*{artifact}/🏅️standards/*/🪆️subsets/*/📚️examples/*{name}")[0]


def solve(cells, options, weights, neighbours, allowed, seed, pinned={}):
    for attempt in range(200):
        chance = random.Random(seed + attempt)
        domain = {cell: {pinned[cell]} if cell in pinned else set(options(cell)) for cell in cells}
        queue = list(cells)
        while True:
            while queue:
                cell = queue.pop()
                for other, direction in neighbours(cell):
                    keep = {b for b in domain[other] if any(allowed(a, b, direction) for a in domain[cell])}
                    if keep != domain[other]:
                        domain[other] = keep
                        queue.append(other)
            if not all(domain.values()):
                break
            open_cells = [cell for cell in cells if len(domain[cell]) > 1]
            if not open_cells:
                return {cell: next(iter(domain[cell])) for cell in cells}
            cell = min(open_cells, key=lambda c: (len(domain[c]), chance.random()))
            names = sorted(domain[cell])
            domain[cell] = {chance.choices(names, [weights[n] for n in names])[0]}
            queue = [cell]
    raise SystemExit("no solution")


def write(name, body, background):
    svg = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 96" width="128" height="96">\n<rect width="128" height="96" fill="{background}"/>\n{body}\n</svg>\n'
    open(f"{SITE}/{name}.svg", "w", encoding="utf-8").write(svg)


def rect(x, y, w, h, fill, extra=""):
    return f'<rect x="{x:g}" y="{y:g}" width="{w:g}" height="{h:g}" fill="{fill}"{extra}/>'


def bitmap():
    text = open(glob.glob(example("bitmap", "flowers-24") + "/🖼️assets/*/*")[0], encoding="utf-8").read()
    pixels = base64.b64decode(re.search(r"input-pixels=(\S+)", text).group(1))
    colours = ["#94c6e8", "#607840", "#3e8e4e", "#e86c8e"]
    rows = [tuple(pixels[y * 24 : y * 24 + 24]) for y in range(24)]
    counts, ground = {}, set()
    for y in range(22):
        for x in range(22):
            pattern = tuple(tuple(rows[y + j][x + i] for i in range(3)) for j in range(3))
            for variant in (pattern, tuple(row[::-1] for row in pattern)):
                counts[variant] = counts.get(variant, 0) + 1
                if y == 21:
                    ground.add(variant)
    patterns = list(counts)
    index = range(len(patterns))
    offsets = {(1, 0): None, (-1, 0): None, (0, 1): None, (0, -1): None}
    for dx, dy in offsets:
        offsets[(dx, dy)] = [{b for b in index if all(patterns[a][j][i] == patterns[b][j - dy][i - dx] for j in range(max(0, dy), min(3, 3 + dy)) for i in range(max(0, dx), min(3, 3 + dx)))} for a in index]
    width, height = 30, 22
    cells = [(x, y) for y in range(height) for x in range(width)]
    bottom = [p for p in index if patterns[p] in ground]
    above = [p for p in index if patterns[p] not in ground]
    # the first seed whose stems all end in a flower, with several flowers
    for seed in range(19, 500):
        result = solve(cells, lambda c: bottom if c[1] == height - 1 else above, [counts[p] for p in patterns], lambda c: [((c[0] + dx, c[1] + dy), (dx, dy)) for dx, dy in offsets if 0 <= c[0] + dx < width and 0 <= c[1] + dy < height], lambda a, b, d: b in offsets[d][a], seed)
        out = [[patterns[result[(min(x, width - 1), min(y, height - 1))]][max(0, y - height + 1)][max(0, x - width + 1)] for x in range(32)] for y in range(24)]
        if not any(2 in row or 3 in row for row in out[:8]) and sum(row.count(3) for row in out) >= 24:
            break
    else:
        raise SystemExit("no tidy meadow")
    body = []
    for y, row in enumerate(out):
        x = 0
        while x < 32:
            end = x
            while end < 32 and row[end] == row[x]:
                end += 1
            if row[x]:
                body.append(rect(x * 4, y * 4, (end - x) * 4, 4, colours[row[x]]))
            x = end
    write("bitmap", "".join(body), colours[0])


def grid2d():
    tiles = {"empty": (3, ()), "pipe-h": (2, "lr"), "pipe-v": (2, "tb"), "elbow-ne": (1, "rt"), "elbow-sw": (1, "lb")}
    width, height, size = 6, 6, 16
    sides = {(1, 0): ("r", "l"), (-1, 0): ("l", "r"), (0, 1): ("b", "t"), (0, -1): ("t", "b")}
    cells = [(x, y) for y in range(height) for x in range(width)]
    neighbours = lambda c: [((c[0] + dx, c[1] + dy), (dx, dy)) for dx, dy in sides if 0 <= c[0] + dx < width and 0 <= c[1] + dy < height]
    result = solve(cells, lambda c: tiles, {n: t[0] if n != "empty" else 1 for n, t in tiles.items()}, neighbours, lambda a, b, d: (sides[d][0] in tiles[a][1]) == (sides[d][1] in tiles[b][1]), 7)
    ends = {"l": (0, 8), "r": (16, 8), "t": (8, 0), "b": (8, 16)}
    body = ['<g transform="translate(16 0)"><path d="' + "".join(f"M{x * size} 0V96" for x in range(1, width)) + "".join(f"M0 {y * size}H96" for y in range(1, height)) + '" stroke="#1e3a47" stroke-width="1"/>']
    path = "".join(f"M{x * size + 8} {y * size + 8}L{x * size + ends[s][0]} {y * size + ends[s][1]}" for (x, y), name in sorted(result.items()) for s in tiles[name][1])
    body.append(f'<path d="{path}" stroke="#38bdf8" stroke-width="4" stroke-linecap="round" fill="none"/></g>')
    write("grid2d", "".join(body), "#0b1d26")


def wfc2d():
    bands = {"grass": (2, "#84cc16", "#4d7c0f", 5), "rock": (1, "#a8a29e", "#57534e", 2), "shore": (2, "#fae8b0", "#d6bc78", 4), "water": (3, "#60a5fa", "#1e40af", 3)}
    pairs = [("grass", "grass"), ("grass", "rock"), ("rock", "rock"), ("shore", "grass"), ("shore", "shore"), ("water", "shore"), ("water", "water")]
    slots = [(64 + 36 * math.cos(math.pi / 3 * i), 48 + 36 * math.sin(math.pi / 3 * i)) for i in range(6)]
    edges = [(i, (i + 1) % 6) for i in range(6)]
    neighbours = lambda c: [(b if a == c else a, 0) for a, b in edges if c in (a, b)]
    # the first seed from the example's own that shows at least three kinds of tile
    for seed in range(88, 500):
        result = solve(range(len(slots)), lambda c: bands, {n: t[0] for n, t in bands.items()}, neighbours, lambda a, b, d: ((a, b) in pairs or (b, a) in pairs) and {a, b} != {"water", "rock"}, seed)
        if len(set(result.values())) >= 3:
            break
    body = ['<path d="' + "".join(f"M{slots[a][0]} {slots[a][1]}L{slots[b][0]} {slots[b][1]}" for a, b in edges) + '" stroke="#94a3b8" stroke-width="1.5"/>']
    for (x, y), slot in zip(slots, sorted(result)):
        _, top, bottom, horizon = bands[result[slot]]
        body.append(rect(x - 9, y - 9, 18, 18, bottom) + rect(x - 9, y - 9, 18, horizon * 18 / 8, top) + rect(x - 9, y - 9, 18, 18, "none", ' stroke="#f7f3e3" stroke-width="1"'))
    write("wfc2d", "".join(body), "#0b1d26")


def shade(colour, factor):
    return "#" + "".join(f"{min(255, int(int(colour[i:i + 2], 16) * factor)):02x}" for i in (1, 3, 5))


def boxes(name, items, background):
    """Isometric boxes (x right, y up, z towards the viewer), painted back to front and fitted into the picture."""
    project = lambda x, y, z: ((x - z) * 0.866, (x + z) * 0.5 - y)
    faces = []
    for x, y, z, w, h, d, colour in sorted(items, key=lambda b: (b[1], b[0] + b[2])):
        top = [(x, y + h, z), (x + w, y + h, z), (x + w, y + h, z + d), (x, y + h, z + d)]
        right = [(x + w, y, z), (x + w, y + h, z), (x + w, y + h, z + d), (x + w, y, z + d)]
        left = [(x, y, z + d), (x + w, y, z + d), (x + w, y + h, z + d), (x, y + h, z + d)]
        faces += [(top, shade(colour, 1.2)), (left, colour), (right, shade(colour, 0.7))]
    points = [project(*p) for face, _ in faces for p in face]
    low = [min(p[i] for p in points) for i in (0, 1)]
    span = [max(p[i] for p in points) - low[i] for i in (0, 1)]
    scale = min(116 / span[0], 86 / span[1])
    offset = [(128 - span[0] * scale) / 2 - low[0] * scale, (96 - span[1] * scale) / 2 - low[1] * scale]
    body = "".join('<polygon points="' + " ".join(f"{px * scale + offset[0]:.1f},{py * scale + offset[1]:.1f}" for px, py in (project(*p) for p in face)) + f'" fill="{colour}" stroke="#0b1d26" stroke-width="0.6" stroke-linejoin="round"/>' for face, colour in faces)
    write(name, body, background)


def grid3d():
    weights = {"air": 4, "floor": 1, "roof": 1.5, "wall": 3}
    colours = {"floor": "#8a8a93", "roof": "#c4604a", "wall": "#d4ccbc"}
    stack = [("air", "air"), ("floor", "air"), ("floor", "wall"), ("roof", "air"), ("wall", "roof"), ("wall", "wall")]
    xs, ys, zs = [1, 2, 2, 1], [3, 1.5, 1.5], [1, 1, 1, 2]
    cells = [(x, y, z) for x in range(4) for y in range(3) for z in range(4)]
    steps = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)]
    neighbours = lambda c: [((c[0] + s[0], c[1] + s[1], c[2] + s[2]), s) for s in steps if 0 <= c[0] + s[0] < 4 and 0 <= c[1] + s[1] < 3 and 0 <= c[2] + s[2] < 4]
    allowed = lambda a, b, s: (a, b) in stack if s[1] == 1 else (b, a) in stack if s[1] == -1 else True
    pinned = {(x, 0, z): "floor" for x in range(4) for z in range(4)}
    pinned[(3, 2, 3)] = "air"
    result = solve(cells, lambda c: weights, weights, neighbours, allowed, 7, pinned)
    at = lambda sizes, i: sum(sizes[:i])
    boxes("grid3d", [(at(xs, x), at(ys, y) + (ys[y] - 0.6 if result[(x, y, z)] == "floor" else 0), at(zs, z), xs[x], ys[y] if result[(x, y, z)] != "floor" else 0.6, zs[z], colours[result[(x, y, z)]]) for x, y, z in cells if result[(x, y, z)] != "air"], "#dbe7ee")


def wfc3d():
    colours = {"pier": "#82828a", "deck": "#c8bea0", "cap": "#5a5a6e"}
    weights = {"pier": 2, "deck": 3, "cap": 1}
    slots = [(1.5, 3, 0, 2, 1, 1), (0, 0, 0, 2, 3, 2), (0, 3, 0, 2, 3, 2), (0, 6, 0, 2, 3, 2), (0, 9, 0, 2, 1, 2)]
    above, beside = [(1, 2), (2, 3), (3, 4)], [(2, 0), (3, 0)]
    neighbours = lambda c: [(b, ("above", 1) if (a, b) in above else ("beside", 0)) for a, b in above + beside if a == c] + [(a, ("above", -1) if (a, b) in above else ("beside", 0)) for a, b in above + beside if b == c]

    def allowed(a, b, relation):
        kind, way = relation
        if kind == "above":
            lower, upper = (a, b) if way == 1 else (b, a)
            return (upper, lower) in [("cap", "deck"), ("cap", "pier")] or {lower, upper} in [{"deck"}, {"deck", "pier"}]
        return {a, b} in [{"deck"}, {"deck", "pier"}, {"pier"}]

    result = solve(range(5), lambda c: colours, weights, neighbours, allowed, 19, {1: "pier"})
    boxes("wfc3d", [(*slots[i], colours[result[i]]) for i in range(5)], "#dbe7ee")


for picture in (bitmap, grid2d, wfc2d, grid3d, wfc3d):
    picture()
