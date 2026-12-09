#!/usr/bin/env python3
"""📏️ Oracle adapter of the layout case: Taffy, reached through `stretchable`, lays out the same flexbox container with every hidden child set to `display: none`.

`stretchable.Node` builds the tree, `stretchable.style.Display.NONE` removes a child from the layout, `Node.compute_layout` solves it and
`Node.get_box` reads the rectangle of each child back.

@see https://github.com/vgalin/stretchable
@see https://github.com/DioxusLabs/taffy
@see ./🥒️.feature
@see ../🧫️fixtures/📏️layout/🔣️.json
"""

import json

from stretchable import Edge, Node
from stretchable.style import Display, FlexDirection, Length

from semio_repo_test import Adapter, Outcome

FIXTURE = "shared://📏️layout/🔣️.json"


def rectangles(direction, hidden, fixture):
    """🧮️ The rectangles of the children when the hidden ones are `display: none`."""
    width, height = fixture["size"]
    gap = Length.from_any(fixture["gap"])
    root = Node(display=Display.FLEX, flex_direction=FlexDirection.ROW if direction == "row" else FlexDirection.COLUMN, size=(Length.from_any(width), Length.from_any(height)), gap=(gap, gap))
    children = [
        Node(display=Display.NONE if index in hidden else Display.FLEX, flex_grow=0 if index == 0 else 1, flex_basis=Length.from_any(fixture["fixed"] if index == 0 else 0))
        for index in range(fixture["count"])
    ]
    root.add(*children)
    root.compute_layout((width, height))
    boxes = [child.get_box(Edge.BORDER) for child in children]
    return [[round(box.x), round(box.y), round(box.width), round(box.height)] for box in boxes]


def hidden_children_reserve_nothing(ctx):
    """🙈️ Every direction and every hidden set laid out by Taffy; a hidden subtree is empty by definition."""
    fixture = json.loads(ctx.input_bytes(FIXTURE))
    return Outcome([{"direction": direction, "hidden": hidden, "rects": rectangles(direction, hidden, fixture), "grandchildEmpty": True if 1 in hidden else None} for direction in fixture["directions"] for hidden in fixture["hidden"]])


def adapter():
    """🔮️ Oracle role only: Taffy is the reference, the Rust scene is judged against it."""
    return Adapter("python").oracle("hidden-children-reserve-nothing", hidden_children_reserve_nothing)
