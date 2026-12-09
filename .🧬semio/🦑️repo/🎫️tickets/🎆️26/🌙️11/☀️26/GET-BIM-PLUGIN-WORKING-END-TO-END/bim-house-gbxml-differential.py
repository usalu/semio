"""🪟️ Compare House gbXML opening identity and geometry independently of XML order."""

import argparse
from collections import Counter
import json
from math import isclose
from pathlib import Path


ROOT = Path.cwd() / "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any"


def raw_openings(model, tag):
    return Counter(
        (tuple(sorted(model.cad(surface))), tuple(sorted(model.cad(opening))), opening.get("openingType"))
        for surface in model.surfaces
        for opening in surface.findall(tag("Opening"))
    )


def equal_rectangle(left, right, tolerance):
    return len(left["offset"]) == len(right["offset"]) and all(
        isclose(a, b, rel_tol=0, abs_tol=tolerance)
        for a, b in zip(
            [left["area"], left["width"], left["height"], *left["offset"]],
            [right["area"], right["width"], right["height"], *right["offset"]],
        )
    )


def compare(oracle, expected, actual):
    left = oracle.measure(expected)
    right = oracle.measure(actual)
    left_raw = raw_openings(expected, oracle.q)
    right_raw = raw_openings(actual, oracle.q)
    left_surfaces, right_surfaces = left["surfaces"], right["surfaces"]
    left_openings = {(surface, key): row for surface, value in left_surfaces.items() for key, row in value["openings"].items()}
    right_openings = {(surface, key): row for surface, value in right_surfaces.items() for key, row in value["openings"].items()}
    changed = [key for key in sorted(left_openings.keys() & right_openings.keys()) if not equal_rectangle(left_openings[key], right_openings[key], oracle.TOLERANCE)]
    removed, added = left_raw - right_raw, right_raw - left_raw
    return {
        "referenceCounts": left["counts"],
        "actualCounts": right["counts"],
        "referenceRawOpenings": left_raw.total(),
        "actualRawOpenings": right_raw.total(),
        "missingSpaceKeys": sorted(left["spaces"].keys() - right["spaces"].keys()),
        "extraSpaceKeys": sorted(right["spaces"].keys() - left["spaces"].keys()),
        "missingSurfaceKeys": len(left_surfaces.keys() - right_surfaces.keys()),
        "extraSurfaceKeys": len(right_surfaces.keys() - left_surfaces.keys()),
        "missingOpeningOccurrences": removed.total(),
        "extraOpeningOccurrences": added.total(),
        "changedOpeningRectangles": len(changed),
        "firstMissingOpenings": sorted(removed.items())[:8],
        "firstExtraOpenings": sorted(added.items())[:8],
        "firstChangedOpeningRectangles": changed[:8],
    }


def main():
    import importlib.util

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("download", type=Path)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    spec = importlib.util.spec_from_file_location("gbxml_oracle", ROOT / "🧪️tests/🌿️export-bim-1-gbxml/🐍️.py")
    oracle = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(oracle)
    reference = oracle.Model((ROOT / "🧪️tests/🧫️fixtures/🌿️gbxml/🏠️house/gbxml.xml").read_bytes())
    download = oracle.Model(args.download.read_bytes())
    result = compare(oracle, reference, download)
    if args.self_test:
        assert result["referenceRawOpenings"] == result["actualRawOpenings"] == 1365
        assert all(result[field] == 0 for field in ("missingOpeningOccurrences", "extraOpeningOccurrences", "changedOpeningRectangles"))
        opening = next(download.root.iter(oracle.q("Opening")))
        opening.getparent().remove(opening)
        altered = compare(oracle, reference, download)
        assert altered["missingOpeningOccurrences"] == 1 and altered["extraOpeningOccurrences"] == 0
        result["selfTestDetectedRemovedOpening"] = True
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
