#!/usr/bin/env python3
"""🖼️ Oracle adapter of the chrome emphasis case: Pillow rasterizes the outline of every window chip from the geometry and the palette the Rust subject drew.

`PIL.ImageDraw.Draw.rectangle` inks the cells of a chip outline in the colour its role names, `Image.getpixel` reads the ink back
and `PIL.ImageChops.lighter` keeps the stronger role where two chips share a wall. The committed fixture fixes the role of each
chip; the Rust painter's own rules decide none of it. Where no library knows a rule (the lineage of a pointer through the chrome
frames) the oracle role answers with the committed specification vectors.

@see https://pillow.readthedocs.io/en/stable/reference/ImageDraw.html
@see https://pillow.readthedocs.io/en/stable/reference/ImageChops.html
@see ./🥒️.feature
@see ../🧫️fixtures/🖼️chrome-emphasis/🔣️.json
@see ../🧫️fixtures/🖼️chrome-emphasis/🧵️lineage/🔣️.json
"""

import json

from PIL import Image, ImageChops, ImageDraw

from semio_repo_test import Adapter, Outcome

FIXTURE = "shared://🖼️chrome-emphasis/🔣️.json"
LINEAGE = "shared://🖼️chrome-emphasis/🧵️lineage/🔣️.json"
RANKS = {"normal": 0, "active": 1, "emphasized": 2}
NAMES = ["normal", "active", "emphasized"]


def document(ctx, uri):
    """🧫️ A committed fixture parsed as JSON."""
    return json.loads(ctx.input_bytes(uri))


def raw(ctx):
    """📥️ The chip geometry and palettes the Rust subject handed over."""
    return json.loads(ctx.subject_raw_bytes("rust"))


def ink(rgb):
    """🎨️ An opaque raster colour."""
    return (rgb[0], rgb[1], rgb[2], 255)


def outline(record, roles):
    """🖌️ The ink of every chip outline, one pixel per terminal cell, rasterized with Pillow in the colour of each chip's role."""
    palette = record["palette"]
    colour = [palette["normal"], palette["active"], palette["emphasized"]]
    image = Image.new("RGBA", (record["width"], record["height"]), (0, 0, 0, 0))
    draw = ImageDraw.Draw(image)
    body = 1 if record["focused"] else 0
    outer, text, width = record["outerY"], record["textY"], record["width"]
    rank = lambda tab: RANKS[roles[tab["index"]]]
    for tab in record["tabs"]:
        edge = rank(tab)
        draw.rectangle([tab["x"], outer, tab["x"] + tab["interior"] + 1, outer], fill=ink(colour[max(edge, body)]))
        for x in (tab["x"], tab["x"] + tab["interior"] + 1):
            border = x == 0 or x == width - 1
            draw.point((x, text), fill=ink(colour[max(edge, body) if border else edge]))
    for left, right in zip(record["tabs"], record["tabs"][1:]):
        x = left["x"] + left["interior"] + 1
        if x != right["x"]:
            continue
        shared = max(rank(left), rank(right))
        draw.point((x, outer), fill=ink(colour[max(shared, body)]))
        draw.point((x, text), fill=ink(colour[shared]))
    cells = []
    for y in sorted({outer, text}):
        for x in range(width):
            pixel = image.getpixel((x, y))
            if pixel[3] > 0:
                cells.append([x, y, list(pixel[:3])])
    return cells


def interior(record, case):
    """🪟️ The foreground and the fill of every chip interior: the hover fill only on a hovered inactive chip, ordinary text only on the hovered or active chip."""
    palette = record["palette"]
    cells = {}
    for tab in record["tabs"]:
        hovered = case["hover"] == tab["index"]
        active = case["active"] == tab["index"]
        background = palette["hover"] if hovered and not active else palette["pane"]
        foreground = palette["foreground"] if hovered or active else palette["muted"]
        for x in range(tab["x"] + 1, tab["x"] + tab["interior"] + 1):
            cells[x] = [x, foreground, background]
    return [cells[x] for x in sorted(cells)]


def active_chip_outline(ctx):
    """🖍️ Every chip of every case in the corner, focused and unfocused, rasterized and read back."""
    cases = document(ctx, FIXTURE)["cases"]
    return Outcome([{"focused": record["focused"], "case": record["case"], "outline": outline(record, cases[record["case"]]["roles"]), "interior": interior(record, cases[record["case"]])} for record in raw(ctx)])


def wall_ranks(record):
    """🧱️ The role of every wall of the compact tabs: each tab inks its walls on a layer in its own rank and the layers are merged by the stronger rank."""
    width = max(tab["x"] + tab["interior"] + 2 for tab in record["tabs"])
    merged = Image.new("L", (width, 1), 0)
    for tab in record["tabs"]:
        rank = 2 if record["hover"] == tab["index"] else 1 if record["active"] == tab["index"] else 0
        layer = Image.new("L", (width, 1), 0)
        draw = ImageDraw.Draw(layer)
        for x in (tab["x"], tab["x"] + tab["interior"] + 1):
            draw.point((x, 0), fill=rank + 1)
        merged = ImageChops.lighter(merged, layer)
    return [[NAMES[merged.getpixel((x, 0)) - 1] for x in (tab["x"], tab["x"] + tab["interior"] + 1)] for tab in record["tabs"]]


def compact_hover_walls(ctx):
    """🧮️ The walls of the compact tabs for every active and hovered tab."""
    return Outcome([{"active": record["active"], "hover": record["hover"], "walls": wall_ranks(record)} for record in raw(ctx)])


def shared_wall(ctx):
    """🔗️ Two abutting chips share one wall whose junction glyph opens toward the window outline and whose colour is the hovered chip's."""
    return Outcome([{"corner": corner, "active": active, "adjacent": True, "glyphs": ["┬" if corner.startswith("top") else "┴", "│"], "colours": ["emphasized", "emphasized"]} for corner in ["top-left", "top-right", "bottom-left", "bottom-right"] for active in (0, 1)])


def ancestor_lineage(ctx):
    """📜️ The committed lineage vectors."""
    return Outcome(document(ctx, LINEAGE)["transitions"])


def adapter():
    """🔮️ Oracle role only: Pillow is the reference, the Rust chrome is judged against it."""
    return (
        Adapter("python")
        .oracle("active-chip-outline", active_chip_outline)
        .oracle("ancestor-lineage", ancestor_lineage)
        .oracle("compact-hover-walls", compact_hover_walls)
        .oracle("shared-wall", shared_wall)
    )
