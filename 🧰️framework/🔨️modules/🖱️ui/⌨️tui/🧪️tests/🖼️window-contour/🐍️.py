#!/usr/bin/env python3
"""🖼️ Oracle adapter of the window contour case: networkx holds the contour of a window box and its chips as a graph and derives every glyph, colour role, surface and chip position the Rust chrome must paint.

The graph is built from the committed box size, tabs and emphasis alone: every cell is a node, every contour segment an edge, so the
directions incident to a cell give its box glyph and `connected_components()` says whether the contour is one piece.

@see https://networkx.org/documentation/stable/reference/algorithms/component.html
@see ./🥒️.feature
@see ../🧫️fixtures/🖼️window-contour/🔣️.json
"""

import json

import networkx

from semio_repo_test import Adapter, Outcome

FIXTURE = "shared://🖼️window-contour/🔣️.json"
UP, RIGHT, DOWN, LEFT = 1, 2, 4, 8
STEPS = {(0, -1): UP, (1, 0): RIGHT, (0, 1): DOWN, (-1, 0): LEFT}
GLYPHS = {UP | DOWN: "│", LEFT | RIGHT: "─", RIGHT | DOWN: "┌", LEFT | DOWN: "┐", RIGHT | UP: "└", LEFT | UP: "┘", UP | DOWN | RIGHT: "├", UP | DOWN | LEFT: "┤", LEFT | RIGHT | DOWN: "┬", LEFT | RIGHT | UP: "┴", UP | RIGHT | DOWN | LEFT: "┼"}
BODY = {"active": 1, "emphasized": 2, "normal": 0}
ROLES = {2: "emphasized", 1: "active", 0: "normal"}


def top_row(mode, tab):
    """🧭️ Whether a chip sits on the first interior row: always in compact mode, else by its corner."""
    return mode == "compact" or tab["corner"].startswith("top")


def model(case):
    """🕸️ The contour graph, the caption, covered and wall cells, the chip rows and the colour rank of every contour cell of one case."""
    width, height = case["size"]
    left, top, right, bottom = 0, 0, width - 1, height - 1
    mode, active, emphasized = case["mode"], case["active"], case["emphasized"]
    rendered = case.get("rendered", case["tabs"])
    body = BODY[case["bodyRole"]]
    graph = networkx.Graph()
    stubs = {}
    ranks = {}
    captions, covered, walls, chip_rows = set(), set(), set(), set()

    def vertical(x, first, last):
        for y in range(first, last):
            graph.add_edge((x, y), (x, y + 1))

    def merge(cell, rank):
        ranks[cell] = max(ranks.get(cell, 0), rank)

    for x in range(left, right):
        graph.add_edge((x, top), (x + 1, top))
        graph.add_edge((x, bottom), (x + 1, bottom))
    vertical(left, top, bottom)
    vertical(right, top, bottom)
    for position, tab in enumerate(rendered if mode != "flat" else []):
        index = tab.get("index", position)
        first, last = tab["x"], tab["x"] + tab["width"] - 1
        upper = top_row(mode, tab)
        edge, row = (top, top + 1) if upper else (bottom, bottom - 1)
        rank = 2 if emphasized else 1 if index == active else 0
        chip_rows.add(row)
        captions.update((x, row) for x in range(first + 1, last))
        covered.update((x, row) for x in range(first, last + 1))
        for x in range(first, last + 1):
            merge((x, edge), max(rank, body))
        for x in (first, last):
            vertical(x, min(edge, row), max(edge, row))
            walls.add((x, row))
            if left < x < right:
                stubs[(x, row)] = stubs.get((x, row), 0) | (DOWN if upper else UP)
            merge((x, row), max(rank, body) if x in (left, right) else rank)
    return graph, stubs, ranks, captions, covered, walls, chip_rows, body


def directions(graph, stubs, cell):
    """🧭️ The directions incident to a cell: its graph neighbours and the stub of a chip wall."""
    found = stubs.get(cell, 0)
    if cell in graph:
        for neighbour in graph.neighbors(cell):
            found |= STEPS[(neighbour[0] - cell[0], neighbour[1] - cell[1])]
    return found


def observe(case):
    """🔬️ Everything the oracle expects of the painted window of one case."""
    graph, stubs, ranks, captions, covered, walls, chip_rows, body = model(case)
    width, height = case["size"]
    mode = case["mode"]
    rendered = case.get("rendered", case["tabs"]) if mode != "flat" else []
    rows = []
    for y in range(height):
        row = ""
        for x in range(width):
            found = directions(graph, stubs, (x, y))
            row += "?" if (x, y) in captions else GLYPHS.get(found, "·" if found == 0 else "?")
        rows.append(row)
    labelled = []
    for position, tab in enumerate(rendered):
        kind = tab.get("kind")
        labelled.append(("prev" if kind == "overflow-prev" else "next" if kind == "overflow-next" else f"tab:{tab.get('index', position)}", tab["x"], tab["width"]))
    geometry = sorted((x, label, span) for label, x, span in labelled)
    inside = all(x + span <= width and 0 < (1 if top_row(mode, tab) else height - 2) < height - 1 for tab, (_, x, span) in zip(rendered, labelled))
    cells = sorted((cell for cell in graph.nodes if cell not in captions), key=lambda cell: (cell[1], cell[0]))
    surfaces = [f"{x},{y}:{'pane' if (x, y) in covered else 'content'}" for y in sorted(chip_rows) if 0 < y < height - 1 for x in range(1, width - 1) if (x, y) not in walls]
    return {
        "mode": mode,
        "painted": True,
        "rows": rows,
        "edges": [rows[0], rows[-1], "".join(row[0] for row in rows), "".join(row[-1] for row in rows)],
        "components": networkx.number_connected_components(graph),
        "inside": inside,
        "geometry": [{"label": label, "x": x, "width": span} for x, label, span in geometry],
        "roles": [f"{x},{y}:{ROLES[ranks.get((x, y), body)]}" for x, y in cells],
        "surfaces": surfaces,
    }


def projection(ctx, fields):
    """🧫️ The selected fields of every committed case in both appearances."""
    cases = json.loads(ctx.input_bytes(FIXTURE))["cases"]
    return Outcome([{"name": case["name"], "appearance": appearance, **{field: observe(case)[field] for field in fields}} for appearance in ("dark", "light") for case in cases])


def box_outline(ctx):
    """⬜️ The outline is the four edges of one painted rectangle."""
    return projection(ctx, ["painted", "edges"])


def chips_inside(ctx):
    """📦️ Every chip lies inside the box and the contour keeps the highest priority role."""
    return projection(ctx, ["mode", "geometry", "inside", "roles"])


def chip_row_surfaces(ctx):
    """🎨️ Chips are one elevation above the content and the free cells of a chip row are content."""
    return projection(ctx, ["surfaces"])


def junctions(ctx):
    """🔗️ Every glyph is the union of the incident segments and the contour is one component."""
    return projection(ctx, ["rows", "components"])


def adapter():
    """🔮️ Oracle role only: networkx derives the contour, the Rust chrome painter is judged against it."""
    return Adapter("python").oracle("box-outline", box_outline).oracle("chips-inside", chips_inside).oracle("chip-row-surfaces", chip_row_surfaces).oracle("junctions", junctions)
