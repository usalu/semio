#!/usr/bin/env python3
"""🚧️ Third-party ORACLE (shapely 2 over GEOS) for the take-off of every railing of `s.bim.model@1`.

The subject (Rust, `semio-s-artifact-bim-model`) derives, for every railing, the length of its path, its height, the number of balusters and the area of one side of its glass or panel
infill. This file reproduces the table from the SAME committed snapshot with a library that has never seen this repository: `shapely` measures the
`LineString` of the path, interpolates the posts at every vertex and equal subdivisions, places the balusters strictly inside every bay and the infill slabs between the posts; the sibling oracle of the planar
solids (`../📦️infer-bim-1-solids-rest`) already audits the volumes and the bounds of the same railings, and its measures of the posts, balusters and infill are read here.

* `length` the length of the path, `height` the authored height;
* `balusters` the balusters strictly inside every bay (`ceil(bay / spacing) - 1` per bay) while the posts stand, `0` when the rail sits at or below the base;
* `surface_area` the area of one side of the infill: for every bay the span between the posts, less half a post on either side, times the height from the infill foot to the underside of the rail.

Every number is a count or a length or an area of boxes, so profiles with arcs are measured too. A railing without a solid (a path of fewer than two points, a zero height or an unusable
profile) has no row (`null`).

Standalone use (no test host needed):

    python 🐍️.py write <path to 🧫️fixtures/💡️inferences>
    python 🐍️.py check <path to 🧫️fixtures/💡️inferences>

@see ../../🔮️oracles/🔣️.json — the registration of the oracle this file answers for
@see ../../🧬️schema/💡️inferences/🧮️quantities/🦀️.rs — the take-off under test
@see ../../🧬️schema/💡️inferences/🧊️element-solids/🛤️railings/🦀️.rs — the railing solid
"""

# region 🔖️Imports
import importlib.util
import json
import sys
from pathlib import Path

import shapely

# endregion 🔖️Imports


# region 🔖️Vocabulary
CASES = ("railings-posts",)
"""🗂️ The element-solids cases whose railings the scenario takes off."""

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
def tables(snapshot):
    """🚧️ The table of a snapshot: one row per railing, `None` for a railing without a solid."""
    solids = rest().railing_rows(snapshot, rest().storey_levels(snapshot))
    return {
        railing_id: None if solids[railing_id] is None else {"length": solids[railing_id]["length"], "height": railing["height"], "balusters": solids[railing_id]["balusters"], "surface_area": solids[railing_id]["infill_area"]}
        for railing_id, railing in sorted(snapshot.get("railings", {}).items())
    }


def canonical(value):
    """🧹️ The JSON form committed to the fixture: floats rounded to 12 decimals so reruns are byte stable."""
    return rest().canonical(value)


# endregion 🔖️Measure


# region 🔖️Handlers
def case_name(uri):
    """🗂️ The case a committed case file belongs to, none for any other input."""
    parts = uri.rstrip("/").split("/")
    return next((name for name in CASES if SOURCE in parts and len(parts) > 1 and parts[-2].endswith(name)), None)


def railings_handler(ctx):
    """🚧️ Oracle answer for the railing take-off of every case the scenario names."""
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

    return Adapter("python").oracle("railings-takeoff", railings_handler)


# endregion 🔖️Handlers


# region 🔖️Standalone
def source_of(root, name):
    """📂️ The committed element-solids case file of `name` under a fixtures root."""
    return next((Path(root) / SOURCE).glob("*" + name)) / "🔣️.json"


def expected_of(root):
    """🚧️ The table of every case, computed from the snapshots alone."""
    return {name: canonical(tables(json.loads(source_of(root, name).read_text(encoding="utf-8"))["snapshot"])) for name in CASES}


def main(arguments):
    """🏃️ `check` compares the committed table with the oracle; `write` regenerates it."""
    command, root = arguments[0], Path(arguments[1])
    target = root / "🚧️railings" / "🔣️.json"
    computed = expected_of(root)
    failures = []
    if command == "write":
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(json.dumps(computed, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    elif json.loads(target.read_text(encoding="utf-8")) != computed:
        failures.append("the committed table differs from the oracle")
    print("shapely %s: %s" % (shapely.__version__, ", ".join("%s %d railings (%d without a solid)" % (name, len(rows), sum(1 for row in rows.values() if row is None)) for name, rows in computed.items())))
    for failure in failures:
        print("[FAIL] %s" % failure)
    print("%s: %s" % (command, "%d problem(s)" % len(failures) if failures else "oracle agrees"))
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

# endregion 🔖️Standalone
