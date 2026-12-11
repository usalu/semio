"""🕳️ Oracle of the drawing-coverage contract: shapely computes, as one-dimensional geometry on the denominator axis, the union of the promised preset bands of the authored presets minus the union of their valid ranges, for the vectors, for the bands of the schema and for every asset of the catalog.

@see https://shapely.readthedocs.io/en/stable/manual.html#shapely.ops.unary_union
@see ./🥒️.feature
"""
import json
from pathlib import Path

from shapely.geometry import LineString
from shapely.ops import linemerge, unary_union

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
VECTORS = json.loads((ROOT / "🧫️fixtures/🕳️valid-range-coverage/🔣️.json").read_text(encoding="utf-8"))


def segment(interval):
    return LineString([(interval[0], 0.0), (interval[1], 0.0)])


def parts(geometry):
    if geometry.is_empty:
        return []
    pieces = getattr(geometry, "geoms", [geometry])
    return sorted([[min(x for x, _ in piece.coords), max(x for x, _ in piece.coords)] for piece in pieces if piece.length > 0])


def holes(bands, ranges):
    authored = [key for key, value in ranges.items() if value != "unavailable"]
    if not authored:
        return []
    promised = unary_union([segment(bands[key]) for key in authored])
    covered = unary_union([segment(ranges[key]) for key in authored])
    return parts(promised.difference(covered))


def case_holes(ctx):
    return Outcome([holes(VECTORS["bands"], case["ranges"]) for case in VECTORS["cases"]])


def schema_bands(ctx):
    bands = json.loads((ROOT / "🧬️schema/🔣️.json").read_text(encoding="utf-8"))["$defs"]["ScaleBands"]["const"]
    whole = unary_union([segment(band) for band in bands.values()])
    tiles = parts(linemerge(whole)) == [[20, 1000]] and parts(whole.difference(segment([20, 1000]))) == [] and whole.length == 980
    return Outcome({"bands": bands, "tiles": tiles})


def catalog_holes(ctx):
    bands = json.loads((ROOT / "🧬️schema/🔣️.json").read_text(encoding="utf-8"))["$defs"]["ScaleBands"]["const"]
    found = []
    catalog = ROOT / "🗂️catalog"
    for category in sorted(path for path in catalog.iterdir() if path.is_dir() and path.name != "🎭️styles"):
        for folder in sorted(path for path in category.iterdir() if path.is_dir()):
            try:
                asset = json.loads((folder / "🔣️.json").read_text(encoding="utf-8"))["asset"]
            except (OSError, ValueError, KeyError, TypeError):
                continue
            representations = asset.get("representations")
            if representations is None:
                continue
            ranges = {key: ([value["validRange"]["minDenominator"], value["validRange"]["maxDenominator"]] if value.get("status") == "authored" else "unavailable") for key, value in representations.items()}
            for start, end in holes(bands, ranges):
                found.append(f"{asset['category']}/{asset['id']} 1:{int(start)}…1:{int(end)}")
    return Outcome(found)


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("promised-bands", case_holes)
        .oracle("validator-findings", case_holes)
        .oracle("independent-oracle", case_holes)
        .oracle("schema-bands", schema_bands)
        .oracle("catalog-holes", catalog_holes)
    )
