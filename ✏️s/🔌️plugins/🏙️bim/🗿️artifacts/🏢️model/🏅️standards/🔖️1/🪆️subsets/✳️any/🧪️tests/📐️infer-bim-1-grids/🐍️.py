#!/usr/bin/env python3
"""📐️ Third-party ORACLE (shapely 2 and numpy) for the grid lines every plan of `s.bim.model@1` draws.

The subject (Rust, `semio-s-artifact-bim-model`) draws, on the plan of every storey of a building, one line per grid line of that building, a bubble at each of its two ends and the label
of the grid line inside each bubble. This file reproduces the primitives from the SAME committed snapshots with libraries that have never seen this repository: `shapely` measures the
`LineString` of the grid line, `numpy` moves the two bubble centres one bubble radius beyond the ends along the line.

* `line` the two ends and the length of the grid line; a grid line of no length is not drawn;
* `bubbles` the bubbles at the start and at the end: their centres lie one radius beyond the end, along the line, and their radius is a bubble of 0.3 m (a 0.6 m circle on the sheet);
* `labels` the label of the grid line at the centre of each bubble, start first.

The table is `{case: {storey: {grid line id: primitives}}}`; a storey without a grid line has no entry. The cases are the committed models with grid lines: the house and the cut heights of
the plan oracle and the house of the schedules.

Standalone use (no test host needed):

    python 🐍️.py write <path to 🧫️fixtures/💡️inferences>
    python 🐍️.py check <path to 🧫️fixtures/💡️inferences>

@see ../../🔮️oracles/🔣️.json — the registration of the oracle this file answers for
@see ../../🧬️schema/💡️inferences/🗺️plan-linework/📍️annotations/🦀️.rs — the grid lines under test
"""

# region 🔖️Imports
import importlib.util
import json
import sys
from pathlib import Path

import numpy as np
import shapely
from shapely.geometry import LineString

# endregion 🔖️Imports


# region 🔖️Vocabulary
CASES = ("🗺️plan-linework/🏡️house", "🗺️plan-linework/🔪️cut-heights", "📋️schedules/🏡️house")
"""🗂️ The committed models with grid lines, `family/case` under the inference fixtures."""

BUBBLE_RADIUS = 0.3
"""⭕️ The radius in metres of the bubble at either end of a grid line."""

MINIMUM = 1e-9
"""⚖️ The length below which a grid line is not drawn."""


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
def primitives_of(grid):
    """📐️ The line, the two bubbles and the two labels of one grid line, none when it has no length."""
    start, end = np.array([grid["start"]["x"], grid["start"]["y"]], dtype=float), np.array([grid["end"]["x"], grid["end"]["y"]], dtype=float)
    length = LineString([tuple(start), tuple(end)]).length
    if length <= MINIMUM:
        return None
    unit = (end - start) / length
    centres = [start - unit * BUBBLE_RADIUS, end + unit * BUBBLE_RADIUS]
    return {
        "line": {"x0": float(start[0]), "y0": float(start[1]), "x1": float(end[0]), "y1": float(end[1]), "length": length},
        "bubbles": [{"x": float(centre[0]), "y": float(centre[1]), "radius": BUBBLE_RADIUS} for centre in centres],
        "labels": [{"x": float(centre[0]), "y": float(centre[1]), "text": grid["label"]} for centre in centres],
    }


def tables(snapshot):
    """📐️ The table of a snapshot: `{storey: {grid line id: primitives}}` for every storey whose building has a drawn grid line."""
    table = {}
    for storey_id, storey in sorted(snapshot["storeys"].items()):
        drawn = {grid_id: primitives_of(grid) for grid_id, grid in sorted(snapshot.get("grids", {}).items()) if grid["building"] == storey["building"]}
        drawn = {grid_id: primitives for grid_id, primitives in drawn.items() if primitives is not None}
        if drawn:
            table[storey_id] = drawn
    return table


def canonical(value):
    """🧹️ The JSON form committed to the fixture: floats rounded to 12 decimals so reruns are byte stable."""
    return rest().canonical(value)


# endregion 🔖️Measure


# region 🔖️Handlers
def case_name(uri):
    """🗂️ The `family/case` a committed snapshot belongs to, none for any other input."""
    parts = uri.rstrip("/").split("/")
    name = "/".join(parts[-4:-2]) if len(parts) >= 4 and parts[-2] == "📸️snapshot" else None
    return name if name in CASES else None


def grids_handler(ctx):
    """📐️ Oracle answer for the grid lines of every case the scenario names."""
    from semio_repo_test import Outcome

    payload = {}
    for uri in ctx.step_input_uris():
        case = case_name(uri)
        if case:
            payload[case] = canonical(tables(json.loads(ctx.input_bytes(uri).decode("utf-8"))))
    return Outcome(payload, raw=json.dumps(payload, separators=(",", ":"), ensure_ascii=False).encode("utf-8"))


def adapter():
    """🧭️ Registration in the ORACLE role only, by the feature's scenario id."""
    from semio_repo_test import Adapter

    return Adapter("python").oracle("grids-plan", grids_handler)


# endregion 🔖️Handlers


# region 🔖️Standalone
def expected_of(root):
    """📐️ The table of every case, computed from the snapshots alone."""
    return {name: canonical(tables(json.loads((Path(root) / name / "📸️snapshot" / "🔣️.json").read_text(encoding="utf-8")))) for name in CASES}


def main(arguments):
    """🏃️ `check` compares the committed table with the oracle; `write` regenerates it."""
    command, root = arguments[0], Path(arguments[1])
    target = root / "📐️grids" / "🔣️.json"
    computed = expected_of(root)
    failures = []
    if command == "write":
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(json.dumps(computed, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    elif json.loads(target.read_text(encoding="utf-8")) != computed:
        failures.append("the committed table differs from the oracle")
    print("shapely %s, numpy %s: %s" % (shapely.__version__, np.__version__, ", ".join("%s %d storeys" % (name, len(rows)) for name, rows in computed.items())))
    for failure in failures:
        print("[FAIL] %s" % failure)
    print("%s: %s" % (command, "%d problem(s)" % len(failures) if failures else "oracle agrees"))
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

# endregion 🔖️Standalone
