#!/usr/bin/env python3
"""🪞️ Third-party ORACLE (numpy) for the cell grid of every curtain wall of `s.bim.model@1`.

The subject (Rust, `semio-s-artifact-bim-model`) infers `curtain-layout`: the resolved vertical extent, the axis length, the cell edges of both directions, the in-grid panel
overrides, the stray and repeated overrides and the grid lines that were left out. This file reproduces the table from the SAME committed snapshots with a library that has never
seen this repository: `numpy` cuts the axis and the height into equal cells (`ceil(extent / spacing - 1e-9)` cells laid out by `linspace`) or keeps the explicit lines that lie
strictly inside the open extent and are not repeated, and reads the overrides in the order of their ids.

* `base_z`, `top_z`, `height` the storey elevation plus the base offset, the top by its constraint (`Unconnected`, `StoreyTop`, `Storey`), and their difference;
* `length` the length of the line or arc of the axis, `area` the length times the height;
* `u_edges`, `v_edges` the cell edges `0 ..= extent` of the direction (the rule of the wall when it has one of its own, else the rule of its type, else one cell);
* `u_panels`, `v_panels` the number of cells, one fewer than the edges;
* `overrides` the in-grid overrides ordered by row, column and id; `stray` the ids outside the grid; `repeated` the ids that address a cell an earlier id already holds;
* `ignored_u`, `ignored_v` the grid lines outside the open extent or repeated, in ascending order.

The cases are the committed element-solids cases of the curtain walls; their snapshots are read in place and the table is committed beside this file's fixtures.

Standalone use (no test host needed):

    python 🐍️.py write <path to 🧫️fixtures/💡️inferences>
    python 🐍️.py check <path to 🧫️fixtures/💡️inferences>

@see ../../🔮️oracles/🔣️.json — the registration of the oracle this file answers for
@see ../../🧬️schema/💡️inferences/🪞️curtain-layout/🦀️.rs — the layout under test
"""

# region 🔖️Imports
import importlib.util
import json
import math
import sys
from pathlib import Path

import numpy as np

# endregion 🔖️Imports


# region 🔖️Vocabulary
EPS = 1e-9
"""⚖️ Distance below which a grid line coincides with an edge or with its neighbour."""

CASES = ("curtain-grid", "curtain-overrides")
"""🗂️ The element-solids cases whose curtain walls the scenario lays out."""

SOURCE = "🧊️element-solids"
"""📂️ The fixture family the snapshots are read from."""


def load_sibling(name):
    """🧭️ Imports the oracle module of the sibling case whose folder ends in `infer-bim-1-<name>` by path (the cases are folders, not packages)."""
    key = "bim_oracle_" + name
    if key not in sys.modules:
        folder = next(Path(__file__).resolve().parents[1].glob("*infer-bim-1-" + name))
        spec = importlib.util.spec_from_file_location(key, folder / "🐍️.py")
        module = importlib.util.module_from_spec(spec)
        sys.modules[key] = module
        spec.loader.exec_module(module)
    return sys.modules[key]


def rest():
    return load_sibling("solids-rest")


# endregion 🔖️Vocabulary


# region 🔖️Measure
def axis_length(axis):
    """📏️ The length of a line or arc axis."""
    (kind, body), = axis.items()
    start, end = (body["start"]["x"], body["start"]["y"]), (body["end"]["x"], body["end"]["y"])
    if kind == "Line":
        return math.hypot(end[0] - start[0], end[1] - start[1])
    _, radius, sweep = rest().arc(start, end, body["bulge"])
    return radius * abs(sweep)


def top_of(top, base_z, own, target):
    """🔝️ The top `z` of a top constraint: unconnected height, the top of the own storey, or the elevation of the constrained storey."""
    (kind, body), = top.items()
    if kind == "Unconnected":
        return base_z + body["height"]
    if kind == "Storey":
        return (target or own)[0] + body["offset"]
    return own[1] + body["offset"]


def edges_of(extent, rule):
    """🕸️ The cell edges `0 ..= extent` under a grid rule and the lines of the rule that were left out, ascending."""
    if rule is None:
        return [0.0, float(extent)], []
    (kind, body), = rule.items()
    if kind == "Spacing":
        spacing = body["spacing"]
        count = max(int(np.ceil(extent / spacing - EPS)), 1) if spacing > 0 and extent > 0 else 1
        return [float(edge) for edge in np.linspace(0.0, extent, count + 1)], []
    positions = np.sort(np.array([position for position in body["positions"] if math.isfinite(position)], dtype=float))
    kept, ignored = [], []
    for position in positions:
        if position > EPS and position < extent - EPS and (not kept or position - kept[-1] > EPS):
            kept.append(float(position))
        else:
            ignored.append(float(position))
    return [0.0, *kept, float(extent)], ignored


def layout_of(snapshot, levels, curtain_id):
    """🪞️ The layout of one curtain wall."""
    curtain = snapshot["curtain_walls"][curtain_id]
    kind = snapshot.get("curtain_wall_types", {}).get(curtain["curtain_wall_type"])
    own = levels[curtain["storey"]]
    (top_kind, top_body), = curtain["top"].items()
    target = levels.get(top_body["storey"]) if top_kind == "Storey" else None
    base_z = own[0] + curtain["base_offset"]
    top_z = top_of(curtain["top"], base_z, own, target)
    height, length = top_z - base_z, axis_length(curtain["axis"])
    u_edges, ignored_u = edges_of(length, curtain.get("u_grid") or (kind["u_grid"] if kind else None))
    v_edges, ignored_v = edges_of(height, curtain.get("v_grid") or (kind["v_grid"] if kind else None))
    u_panels, v_panels = len(u_edges) - 1, len(v_edges) - 1
    held, overrides, stray, repeated = {}, [], [], []
    for override_id in sorted(snapshot.get("curtain_panel_overrides", {})):
        row = snapshot["curtain_panel_overrides"][override_id]
        if row["curtain"] != curtain_id:
            continue
        if row["u"] >= u_panels or row["v"] >= v_panels:
            stray.append(override_id)
        elif (row["u"], row["v"]) in held:
            repeated.append(override_id)
        else:
            held[(row["u"], row["v"])] = override_id
            overrides.append({"u": row["u"], "v": row["v"], "id": override_id})
    overrides.sort(key=lambda cell: (cell["v"], cell["u"], cell["id"]))
    return {
        "base_z": base_z,
        "top_z": top_z,
        "height": height,
        "length": length,
        "area": length * height,
        "u_panels": u_panels,
        "v_panels": v_panels,
        "u_edges": u_edges,
        "v_edges": v_edges,
        "overrides": overrides,
        "stray": stray,
        "repeated": repeated,
        "ignored_u": ignored_u,
        "ignored_v": ignored_v,
    }


def tables(snapshot):
    """🪞️ The table of a snapshot: one row per curtain wall."""
    levels = rest().storey_levels(snapshot)
    return {curtain_id: layout_of(snapshot, levels, curtain_id) for curtain_id in sorted(snapshot.get("curtain_walls", {}))}


def canonical(value):
    """🧹️ The JSON form committed to the fixture: floats rounded to 12 decimals so reruns are byte stable."""
    return rest().canonical(value)


# endregion 🔖️Measure


# region 🔖️Handlers
def case_name(uri):
    """🗂️ The case a committed case file belongs to, none for any other input."""
    parts = uri.rstrip("/").split("/")
    return next((name for name in CASES if SOURCE in parts and len(parts) > 1 and parts[-2].endswith(name)), None)


def layout_handler(ctx):
    """🪞️ Oracle answer for the curtain layouts of every case the scenario names."""
    from semio_repo_test import Outcome

    payload = {}
    for uri in ctx.step_input_uris():
        case = case_name(uri)
        if case:
            payload[case] = canonical(tables(json.loads(ctx.input_bytes(uri).decode("utf-8"))["snapshot"]))
    return Outcome(payload, raw=json.dumps(payload, separators=(",", ":"), ensure_ascii=False).encode("utf-8"))


def adapter():
    """🧭️ Registration in the ORACLE role only, by the feature's scenario id."""
    from semio_repo_test import Adapter

    return Adapter("python").oracle("curtain-layout", layout_handler)


# endregion 🔖️Handlers


# region 🔖️Standalone
def source_of(root, name):
    """📂️ The committed element-solids case file of `name` under a fixtures root."""
    return next((Path(root) / SOURCE).glob("*" + name)) / "🔣️.json"


def expected_of(root):
    """🪞️ The table of every case, computed from the snapshots alone."""
    return {name: canonical(tables(json.loads(source_of(root, name).read_text(encoding="utf-8"))["snapshot"])) for name in CASES}


def main(arguments):
    """🏃️ `check` compares the committed table with the oracle; `write` regenerates it."""
    command, root = arguments[0], Path(arguments[1])
    target = root / "🪞️curtain-layout" / "🔣️.json"
    computed = expected_of(root)
    failures = []
    if command == "write":
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(json.dumps(computed, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    elif json.loads(target.read_text(encoding="utf-8")) != computed:
        failures.append("the committed table differs from the oracle")
    print("numpy %s: %s" % (np.__version__, ", ".join("%s %d curtain walls" % (name, len(rows)) for name, rows in computed.items())))
    for failure in failures:
        print("[FAIL] %s" % failure)
    print("%s: %s" % (command, "%d problem(s)" % len(failures) if failures else "oracle agrees"))
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

# endregion 🔖️Standalone
