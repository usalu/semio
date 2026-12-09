#!/usr/bin/env python3
"""🌳️ Oracle adapter of the tree emphasis case: Pillow rasterizes the colour planes of a tree whose hovered path, labels, chevrons and guides this adapter derives from the fixture's items on its own.

The parent of every item is rebuilt from the depths of the committed items, the path of the hovered item is walked up from it, the
role of every label and guide follows from the path, the selection and the filter, and `PIL.ImageDraw` inks the foreground and the
background plane in the palette colours the Rust subject handed over. Where no library knows a rule (the pointer and clip
observations) the oracle role answers with the committed specification vectors.

@see https://pillow.readthedocs.io/en/stable/reference/ImageDraw.html
@see ./🥒️.feature
@see ../🧫️fixtures/🌳️tree-emphasis/🔣️.json
@see ../🧫️fixtures/🌳️tree-emphasis/🧵️vectors/🔣️.json
"""

import json

from PIL import Image, ImageDraw

from semio_repo_test import Adapter, Outcome

FIXTURE = "shared://🌳️tree-emphasis/🔣️.json"
VECTORS = "shared://🌳️tree-emphasis/🧵️vectors/🔣️.json"
WIDTH = 20
BACKGROUNDS = {"active": "backgroundActive", "hover": "backgroundHover", "window": "backgroundWindow"}


def document(ctx, uri):
    """🧫️ A committed fixture parsed as JSON."""
    return json.loads(ctx.input_bytes(uri))


def raw(ctx):
    """📥️ The palettes and glyphs the Rust subject handed over."""
    return json.loads(ctx.subject_raw_bytes("rust"))


def parents_of(items):
    """🌿️ The parent of every item, rebuilt from the depths of a pre-order forest."""
    parents, stack = [], []
    for index, (_, depth) in enumerate(items):
        del stack[depth:]
        parents.append(stack[-1] if stack else None)
        stack.append(index)
    return parents


def ancestors_of(item, parents):
    """🧭️ The ancestors of an item from the root down."""
    found, parent = [], parents[item]
    while parent is not None:
        found.insert(0, parent)
        parent = parents[parent]
    return found


def path_of(hover, parents):
    """🛤️ The hovered item and every ancestor of it."""
    return set() if hover is None else {hover, *ancestors_of(hover, parents)}


def is_folder(item, items):
    """📁️ Whether the next item of the forest is deeper than this one."""
    return item + 1 < len(items) and items[item + 1][1] > items[item][1]


def row_roles(case, row, items, parents):
    """🎭️ The label role, the background and the guide roles of one visible row."""
    item = row["item"]
    path = path_of(case["hover"], parents)
    ancestors = ancestors_of(item, parents)
    text = " ".join(items[index][0] for index in [*ancestors, item]).lower()
    matched = all(token in text for token in case["query"].lower().split())
    label = "active" if item == case["selected"] else "emphasized" if item in path else "muted" if case["query"].strip() and not matched else "foreground"
    background = "active" if item == case["selected"] else "hover" if item == case["hover"] else "window"
    guides = ["emphasized" if ancestor in path and ancestor != case["hover"] else "normal" for ancestor in ancestors]
    return label, background, guides


def planes(case, record, items, parents):
    """🖌️ The foreground and the background plane of a case, one pixel per terminal cell, rasterized with Pillow."""
    palette = record["palette"]
    height = len(case["rows"])
    foreground = Image.new("RGB", (WIDTH, height), (0, 0, 0))
    background = Image.new("RGB", (WIDTH, height), (0, 0, 0))
    ink = ImageDraw.Draw(foreground)
    fill = ImageDraw.Draw(background)
    for y, row in enumerate(case["rows"]):
        label, shade, guides = row_roles(case, row, items, parents)
        indent = items[row["item"]][1] * 2
        fill.rectangle([0, y, WIDTH - 1, y], fill=tuple(palette[BACKGROUNDS[shade]]))
        for x in range(WIDTH):
            role = guides[x // 2] if x < indent and x % 2 == 0 else label
            ink.point((x, y), fill=tuple(palette[role]))
    plane = lambda image: [[list(image.getpixel((x, y))) for x in range(WIDTH)] for y in range(height)]
    return plane(foreground), plane(background)


def marker_of(case, item, items, glyphs):
    """🔽️ The chevron of a row: blank on a leaf, open on an expanded folder or while a filter shows the matches."""
    if not is_folder(item, items):
        return " "
    return glyphs["expanded"] if item in case["expanded"] or case["query"] != "" else glyphs["collapsed"]


def paint_tree_path(ctx):
    """🖌️ One fixture case painted in both appearances and both glyph sets, judged cell for cell against the rasterized planes."""
    fixture = document(ctx, FIXTURE)
    name = ctx.row()
    case = next(found for found in fixture["cases"] if found["name"] == name)
    items = fixture["items"]
    parents = parents_of(items)
    projection = []
    for record in raw(ctx):
        glyphs = record["glyphSet"]
        roles = [row_roles(case, row, items, parents) for row in case["rows"]]
        for row, (label, shade, guides) in zip(case["rows"], roles):
            assert (row["label"], row["background"], row["guides"]) == (label, shade, guides), "the committed row %s of case %s departs from the independently derived roles" % (row["item"], name)
        foreground, background = planes(case, record, items, parents)
        projection.append(
            {
                "appearance": record["appearance"],
                "glyphs": record["glyphs"],
                "items": [row["item"] for row in case["rows"]],
                "markers": [marker_of(case, row["item"], items, glyphs) for row in case["rows"]],
                "guides": [[glyphs["track"]] * len(guides) for _, _, guides in roles],
                "bold": [[label == "emphasized"] * 2 for label, _, _ in roles],
                "fg": foreground,
                "bg": background,
            }
        )
    return Outcome(projection)


def expanded_folder_hover(ctx):
    """📂️ The expanded-folder case as colours: Root and Folder emphasized, Root's guides emphasized below it, Folder's own guides normal."""
    fixture = document(ctx, FIXTURE)
    case = next(found for found in fixture["cases"] if found["name"] == "expanded-folder")
    items = fixture["items"]
    parents = parents_of(items)
    projection = []
    for record in raw(ctx):
        palette = record["palette"]
        rows = []
        for row in case["rows"]:
            label, shade, guides = row_roles(case, row, items, parents)
            rows.append({"item": row["item"], "label": palette[label], "marker": palette[label], "guides": [palette[guide] for guide in guides], "background": palette[BACKGROUNDS[shade]]})
        projection.append({"appearance": record["appearance"], "rows": rows})
    return Outcome(projection)


def bold_when_colors_equal(ctx):
    """💪️ The bold attribute of the hovered path: bold on every path row except the selected one, which keeps its focused or unfocused selection attributes."""
    fixture = document(ctx, FIXTURE)
    items = fixture["items"]
    path = path_of(2, parents_of(items))
    return Outcome(
        [
            {"appearance": appearance, "selected": selected, "focused": focused, "bold": [[(not focused) if item == selected else item in path] * 2 for item in range(len(items))]}
            for appearance in ("dark", "light")
            for selected, focused in ((1, True), (1, False), (6, True), (6, False))
        ]
    )


def rebuild_hover(ctx):
    """🔁️ The committed rebuild and pointer observations."""
    vectors = document(ctx, VECTORS)
    return Outcome({"rebuild": vectors["rebuild"], "pointer": vectors["pointer"]})


def clip_nested_tree(ctx):
    """✂️ The committed clip observations."""
    return Outcome({"clip": document(ctx, VECTORS)["clip"]})


def adapter():
    """🔮️ Oracle role only: Pillow is the reference, the Rust tree is judged against it."""
    return (
        Adapter("python")
        .oracle("paint-tree-path", paint_tree_path)
        .oracle("expanded-folder-hover", expanded_folder_hover)
        .oracle("bold-when-colors-equal", bold_when_colors_equal)
        .oracle("rebuild-hover", rebuild_hover)
        .oracle("clip-nested-tree", clip_nested_tree)
    )
