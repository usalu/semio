#!/usr/bin/env python3
"""🏯️ Third-party ORACLE (shapely 2 over GEOS) for the take-off of every planar roof of `s.bim.model@1`.

The subject (Rust, `semio-s-artifact-bim-model`) derives, for every roof, the eave outline (the footprint grown by the overhang with a mitre of at most four overhangs), its area and
perimeter, the thickness of the roof type, the area of the visible upper surface of the first layer and the net volume of the solid. This file reproduces the table from the SAME
committed snapshot with a library that has never seen this repository: `shapely` grows the footprint with a mitred `buffer`, measures `Polygon.area` and `Polygon.length`, and the
sibling shapely oracle of the roof solids (`../📦️infer-bim-1-solids-rest`, which also reads the independent `py_straight_skeleton` library) gives the volume.

* `gross_area`, `net_area` the area of the eave outline, `perimeter` its length, `width` the sum of the layer thicknesses of the roof type;
* `surface_area` the upper surface of the roof: the eave area over `cos(pitch)` for a shed, gable or hip roof with a valid pitch (every plane of such a roof has the pitch of the shape),
  the eave area for a flat roof and for every roof that falls back to a flat one; absent (`null`) for a mansard, whose two pitches split the area in a way only its skeleton knows;
* `net_volume` the volume of the solid.

A roof with a curved footprint is left out on both sides (its arcs are tessellated within a chord tolerance, which the solids oracle audits). A roof without a solid (its type is unknown
or has no layers, or its footprint is not a simple polygon) has no row (`null`).

Standalone use (no test host needed):

    python 🐍️.py write <path to 🧫️fixtures/💡️inferences>
    python 🐍️.py check <path to 🧫️fixtures/💡️inferences>

@see ../../🔮️oracles/🔣️.json — the registration of the oracle this file answers for
@see ../../🧬️schema/💡️inferences/🧮️quantities/🦀️.rs — the take-off under test
@see ../../🧬️schema/💡️inferences/🧊️element-solids/🏠️roofs/🦀️.rs — the roof solid
"""

# region 🔖️Imports
import importlib.util
import json
import math
import sys
from pathlib import Path

import shapely
from shapely.geometry import Polygon

# endregion 🔖️Imports


# region 🔖️Vocabulary
CASES = ("roofs-shapes",)
"""🗂️ The element-solids cases whose roofs the scenario takes off."""

SOURCE = "🧊️element-solids"
"""📂️ The fixture family the snapshots are read from."""

MITRE = 4.0
"""📐️ The longest mitre of the eave outline, in overhangs."""

SLOPED = ("Shed", "Gable", "Hip")
"""📐️ The shapes whose every plane has the pitch of the shape."""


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
def is_curved(roof):
    """🌙️ Whether any edge of the footprint is an arc."""
    return any(abs(vertex["bulge"]) > 1e-12 for vertex in roof["footprint"])


def surface_of(roof, area):
    """🏠️ The upper surface of a roof over an eave outline of `area`, none for a mansard."""
    shape = roof["shape"]
    (name, body), = shape.items() if isinstance(shape, dict) else ((shape, {}),)
    if name == "Mansard":
        return None
    if name in SLOPED and 0.0 <= body["pitch"] < math.pi / 2 - 1e-6:
        return area / math.cos(body["pitch"])
    return area


def row_of(roof, solid):
    """🏯️ The row of one roof with a solid."""
    footprint = Polygon([(vertex["point"]["x"], vertex["point"]["y"]) for vertex in roof["footprint"]])
    eave = footprint.buffer(roof["overhang"], join_style="mitre", mitre_limit=MITRE) if roof["overhang"] > 0.0 else footprint
    return {
        "gross_area": eave.area,
        "net_area": eave.area,
        "perimeter": eave.length,
        "width": solid["thickness"],
        "surface_area": surface_of(roof, eave.area),
        "net_volume": solid["volume"],
    }


def tables(snapshot):
    """🏯️ The table of a snapshot: one row per straight roof, `None` for a roof without a solid."""
    solids = rest().roof_rows(snapshot, rest().storey_levels(snapshot))
    return {roof_id: (row_of(roof, solids[roof_id]) if solids[roof_id] is not None else None) for roof_id, roof in sorted(snapshot.get("roofs", {}).items()) if not is_curved(roof)}


def canonical(value):
    """🧹️ The JSON form committed to the fixture: floats rounded to 12 decimals so reruns are byte stable."""
    return rest().canonical(value)


# endregion 🔖️Measure


# region 🔖️Handlers
def case_name(uri):
    """🗂️ The case a committed case file belongs to, none for any other input."""
    parts = uri.rstrip("/").split("/")
    return next((name for name in CASES if SOURCE in parts and len(parts) > 1 and parts[-2].endswith(name)), None)


def roofs_handler(ctx):
    """🏯️ Oracle answer for the roof take-off of every case the scenario names."""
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

    return Adapter("python").oracle("roofs-takeoff", roofs_handler)


# endregion 🔖️Handlers


# region 🔖️Standalone
def source_of(root, name):
    """📂️ The committed element-solids case file of `name` under a fixtures root."""
    return next((Path(root) / SOURCE).glob("*" + name)) / "🔣️.json"


def expected_of(root):
    """🏯️ The table of every case, computed from the snapshots alone."""
    return {name: canonical(tables(json.loads(source_of(root, name).read_text(encoding="utf-8"))["snapshot"])) for name in CASES}


def main(arguments):
    """🏃️ `check` compares the committed table with the oracle; `write` regenerates it."""
    command, root = arguments[0], Path(arguments[1])
    target = root / "🏯️roofs" / "🔣️.json"
    computed = expected_of(root)
    failures = []
    if command == "write":
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(json.dumps(computed, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    elif json.loads(target.read_text(encoding="utf-8")) != computed:
        failures.append("the committed table differs from the oracle")
    print("shapely %s: %s" % (shapely.__version__, ", ".join("%s %d roofs (%d without a solid)" % (name, len(rows), sum(1 for row in rows.values() if row is None)) for name, rows in computed.items())))
    for failure in failures:
        print("[FAIL] %s" % failure)
    print("%s: %s" % (command, "%d problem(s)" % len(failures) if failures else "oracle agrees"))
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

# endregion 🔖️Standalone
