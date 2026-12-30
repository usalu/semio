"""Authoring model of the three bitmap examples: hand-drawn samples as character rows."""


def brick_rows():
    """Running-bond courses two pixels high; every brick has one shade, lengths and offsets vary."""
    courses = ["aaaaa.bbbbbbb.ccccc.", "cc.aaaaaaa.bbbbb.ccc", "bbbbbbb.ccccc.aaaaa.", "aaa.ccccc.aaaaaaa.aa", "ccccc.aaaaa.bbbbbbb.", "b.ccccccc.aaaaa.bbbb"]
    rows = []
    for course in courses:
        rows += [course, course, "." * len(course)]
    return rows


SKYLINE_ROWS = [
    "..*.............*.......",
    "........|...........*...",
    "......BBBBB.............",
    "......ByByB.......|.....",
    "......BBBBB..*..CCCCC...",
    "..|...ByBBB.....CyCyC...",
    ".AAAA.BBByB.....CCCCC...",
    ".AyAA.ByByB.....CyCCC...",
    ".AAAA.BBBBB.....CCCyC...",
    ".AAyA.ByByB.BBB.CyCyC...",
    ".AAAA.BBBBB.ByB.CCCCC...",
    ".AyAA.BByBB.BBB.CCyCC...",
    ".AAAA.BBBBB.ByB.CyCCC...",
    "=AAAA=BBBBB=BBB=CCCCC===",
    "########################",
    "########################",
    "########################",
]

KNOT_TILES = {
    "x": ["#o#o#", "o#o#o", "#o#o#", "o#o#o", "#o#o#"],
}


def knot_rows():
    """A plait: two families of diagonal strands crossing over and under, broken into loops by walls."""
    cell = 6
    plan = ["XXXX", "X-XX", "XXX|", "|XXX"]
    size = cell * 4
    grid = [["."] * size for _ in range(size)]
    for cy, plan_row in enumerate(plan):
        for cx, kind in enumerate(plan_row):
            ox, oy = cx * cell, cy * cell
            if kind == "X":
                art = ["r....g", ".r..g.", "..rg..", "..gr..", ".g..r.", "g....r"]
            elif kind == "-":
                art = ["r....g", ".rrgg.", "......", "......", ".ggrr.", "g....r"]
            else:
                art = ["r....g", ".r..g.", ".r..g.", ".g..r.", ".g..r.", "g....r"]
            for y in range(cell):
                for x in range(cell):
                    grid[oy + y][ox + x] = art[y][x]
    return ["".join(row) for row in grid]


ALL = [
    dict(id="brick-wall", label=("Brick Wall", "Ziegelmauer"), icon="brick-wall", seed=4, rows=brick_rows(), n=3, symmetry=2, width=36, height=30, periodic=True, ground=None,
         colors={".": (206, 196, 180), "a": (164, 74, 52), "b": (186, 92, 58), "c": (138, 58, 46)}, order=".abc"),
    dict(id="city-skyline", label=("City Skyline", "Stadtsilhouette"), icon="building-2", seed=9, rows=SKYLINE_ROWS, n=3, symmetry=2, width=40, height=26, periodic=False, ground="#", periodic_input=False,
         colors={".": (26, 32, 62), "*": (232, 232, 208), "|": (150, 150, 162), "A": (74, 82, 112), "B": (58, 98, 108), "C": (104, 78, 112), "y": (250, 204, 82), "=": (112, 112, 120), "#": (40, 40, 46)}, order=".*|ABCy=#"),
    dict(id="celtic-knots", label=("Celtic Knots", "Keltische Knoten"), icon="infinity", seed=6, rows=knot_rows(), n=3, symmetry=2, width=36, height=36, periodic=True, ground=None,
         colors={".": (28, 58, 48), "r": (228, 178, 72), "g": (232, 224, 200)}, order=".rg"),
]

for example in ALL:
    example["rows"] = list(example["rows"])
    example["index"] = [[example["order"].index(c) for c in row] for row in example["rows"]]
