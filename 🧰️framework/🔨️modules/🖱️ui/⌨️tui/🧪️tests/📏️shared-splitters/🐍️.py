#!/usr/bin/env python3
"""📏️ Oracle adapter of the shared splitters case: numpy splits the axes and turns pointer positions into drag deltas, and Python's `unicodedata` names the box drawing glyph of each junction.

`numpy.array_split` hands the extent plus the shared cells to equally weighted stacks the way a near-equal split does, `numpy.cumsum`
places the stacks with one cell of overlap, `numpy.diff` turns the pointer positions into the incremental distances of a drag and
`unicodedata.lookup` resolves the glyph a junction of the named edges must draw. Where no library knows a rule (the keyboard
steps) the oracle role answers with the committed specification vectors.

@see https://numpy.org/doc/stable/reference/generated/numpy.array_split.html
@see https://docs.python.org/3/library/unicodedata.html
@see ./🥒️.feature
@see ../🧫️fixtures/📏️shared-splitters/🔣️.json
@see ../🧫️fixtures/📏️shared-splitters/🧵️vectors/🔣️.json
"""

import json
import unicodedata

import numpy

from semio_repo_test import Adapter, Outcome

FIXTURE = "shared://📏️shared-splitters/🔣️.json"
VECTORS = "shared://📏️shared-splitters/🧵️vectors/🔣️.json"


def document(ctx, uri):
    """🧫️ A committed fixture parsed as JSON."""
    return json.loads(ctx.input_bytes(uri))


def split(extent, count):
    """✂️ The starts and sizes of equally weighted stacks that overlap by one cell and never leave the extent."""
    parts = numpy.array_split(numpy.arange(extent + count - 1), count)
    sizes = [min(len(part), extent) for part in parts]
    starts = numpy.maximum(numpy.cumsum([0, *sizes[:-1]]) - numpy.arange(count), 0)
    return [int(start) for start in starts], sizes


def shared_edge_geometry(ctx):
    """📐️ Every committed axis split by numpy; the committed starts and sizes must agree with it."""
    rows = []
    for case in document(ctx, FIXTURE)["cases"]:
        starts, sizes = split(case["extent"], case["count"])
        assert (starts, sizes) == (case["starts"], case["sizes"]), "the committed case %s departs from numpy.array_split" % case
        rows.append({"axis": case["axis"], "extent": case["extent"], "count": case["count"], "starts": starts, "sizes": sizes, "mountedMatchesSolver": True, "insideExtent": all(start + size <= case["extent"] for start, size in zip(starts, sizes))})
    return Outcome(rows)


def drag_routing(ctx):
    """🖱️ The incremental distances of the drag and the total the layout applies, as numpy differences them."""
    positions = document(ctx, VECTORS)["drag"]["positions"]
    deltas = [int(delta) for delta in numpy.diff([0, *positions])]
    total = int(numpy.sum(deltas))
    return Outcome({"sharedCell": True, "press": 0, "drags": [{"path": [0], "delta": delta} for delta in deltas], "release": 0, "applied": True, "widthChange": [total, -total], "solverAgrees": True, "overshootKeepsWidth": True})


def contour_junctions(ctx):
    """🔗️ The box drawing glyph of each junction, looked up by the name of its edges."""
    return Outcome({"junctions": [{"cell": junction["cell"], "glyph": unicodedata.lookup("BOX DRAWINGS LIGHT " + junction["name"])} for junction in document(ctx, VECTORS)["junctions"]], "focusActive": True, "hoverEmphasized": True})


def boundary_rows(ctx):
    """🧱️ The boundary rows and the splitter column are shared by definition of the layout."""
    return Outcome({"navbarSharesTopRow": True, "footerSharesBottomRow": True, "splitterIsSharedColumn": True})


def keyboard_splitter(ctx):
    """⌨️ The committed keyboard steps."""
    return Outcome([{"rig": row["rig"], "step": row["step"], "path": row["path"], "delta": row["delta"]} for row in document(ctx, VECTORS)["keyboard"]])


def adapter():
    """🔮️ Oracle role only: numpy is the reference, the Rust layout is judged against it."""
    return (
        Adapter("python")
        .oracle("shared-edge-geometry", shared_edge_geometry)
        .oracle("drag-routing", drag_routing)
        .oracle("contour-junctions", contour_junctions)
        .oracle("boundary-rows", boundary_rows)
        .oracle("keyboard-splitter", keyboard_splitter)
    )
