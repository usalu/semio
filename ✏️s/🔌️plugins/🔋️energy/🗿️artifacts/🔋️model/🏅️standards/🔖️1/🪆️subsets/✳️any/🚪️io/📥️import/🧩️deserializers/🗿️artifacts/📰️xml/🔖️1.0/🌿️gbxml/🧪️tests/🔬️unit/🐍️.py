"""Independent reading of the gbXML fixtures with Python's own XML parser, unit factors and polygon area.

Writes `../🧫️fixtures/expected.json`, which the Rust importer test compares its model against. Run with `--check` to fail on drift.
"""
import json
import math
import sys
import xml.etree.ElementTree as ElementTree
from pathlib import Path

HERE = Path(__file__).resolve().parent
FIXTURES = HERE.parent / "🧫️fixtures"
SUBSET = next(parent for parent in HERE.parents if parent.name == "✳️any" and parent.parent.name == "🪆️subsets")
PLUGINS = next(parent for parent in HERE.parents if parent.name == "🔌️plugins")
BIM = PLUGINS / "🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🌿️gbxml"
NS = {"g": "http://www.gbxml.org/schema"}
LENGTH = {"Meters": 1.0, "Feet": 0.3048}
WINDOWS = {"FixedWindow", "OperableWindow", "FixedSkylight", "OperableSkylight"}
INTERIOR = {"InteriorWall", "InteriorFloor", "Ceiling", "Air"}


def ring(element, scale):
    loop = element.find("g:PlanarGeometry/g:PolyLoop", NS)
    return [[float(c.text) * scale for c in point.findall("g:Coordinate", NS)] for point in loop.findall("g:CartesianPoint", NS)]


def area(points):
    total = [0.0, 0.0, 0.0]
    for index in range(1, len(points) - 1):
        u = [points[index][i] - points[0][i] for i in range(3)]
        v = [points[index + 1][i] - points[0][i] for i in range(3)]
        total = [total[0] + u[1] * v[2] - u[2] * v[1], total[1] + u[2] * v[0] - u[0] * v[2], total[2] + u[0] * v[1] - u[1] * v[0]]
    return math.sqrt(sum(value * value for value in total)) / 2.0


def facts(path):
    root = ElementTree.parse(path).getroot()
    scale = LENGTH[root.get("lengthUnit")]
    surfaces = root.findall("g:Campus/g:Surface", NS)
    spaces = root.findall("g:Campus/g:Building/g:Space", NS)
    model_surfaces, model_area, windows, window_area, shades = 0, 0.0, 0, 0.0, 0
    for surface in surfaces:
        kind = surface.get("surfaceType")
        if kind == "Shade":
            shades += 1
            continue
        adjacent = {a.get("spaceIdRef") for a in surface.findall("g:AdjacentSpaceId", NS)}
        if not adjacent:
            continue
        sides = 2 if len(adjacent) == 2 else 1
        model_surfaces += sides
        model_area += sides * area(ring(surface, scale))
        if sides == 1:
            for opening in surface.findall("g:Opening", NS):
                if opening.get("openingType") in WINDOWS:
                    windows += 1
                    window_area += area(ring(opening, scale))
    volume_scale = 0.3048**3 if root.get("volumeUnit") == "CubicFeet" else 1.0
    area_scale = 0.3048**2 if root.get("areaUnit") == "SquareFeet" else 1.0
    return {
        "zones": len({s.get("zoneIdRef") or s.get("id") for s in spaces}),
        "spaces": len(spaces),
        "surfaces": model_surfaces,
        "surfaceAreaM2": round(model_area, 6),
        "windows": windows,
        "windowAreaM2": round(window_area, 6),
        "shades": shades,
        "volumeM3": round(sum(float(s.findtext("g:Volume", "0", NS)) for s in spaces) * volume_scale, 6),
        "floorAreaM2": round(sum(float(s.findtext("g:Area", "0", NS)) for s in spaces) * area_scale, 6),
    }


def quantities(path):
    """The converted values of the imperial fixture, from factors stated here independently."""
    root = ElementTree.parse(path).getroot()
    text = lambda query: float(root.find(query, NS).text)
    foot, btu_h = 0.3048, 0.29307107
    brick = "g:Material[@id='ma-brick']/"
    return {
        "brickThicknessM": text(brick + "g:Thickness") * 0.0254,
        "brickConductivityWMK": text(brick + "g:Conductivity") * btu_h / foot * 1.8,
        "brickDensityKgM3": text(brick + "g:Density") * 0.45359237 / foot**3,
        "brickSpecificHeatJKgK": text(brick + "g:SpecificHeat") * 4186.8,
        "insulationResistanceM2KW": text("g:Material[@id='ma-insulation']/g:R-value") * foot**2 / (btu_h * 1.8),
        "windowUWM2K": text("g:WindowType/g:U-value") * btu_h / foot**2 * 1.8,
        "lightingWM2": text("g:Campus/g:Building/g:Space/g:LightPowerPerArea") / foot**2,
        "peoplePerM2": 2.0 / (100.0 * foot**2),
        "personHeatW": 450.0 * btu_h,
        "heatingSetpointC": (text("g:Zone/g:DesignHeatT") - 32.0) / 1.8,
        "coolingSetpointC": (text("g:Zone/g:DesignCoolT") - 32.0) / 1.8,
        "outdoorAirPerPersonM3S": text("g:Zone/g:OAFlowPerPerson") * foot**3 / 60.0,
        "elevationM": text("g:Campus/g:Location/g:Elevation") * foot,
        "windowSillM": 3.0 * foot,
        "windowHeightM": 4.0 * foot,
        "visibleTransmittance": float(root.find("g:WindowType/g:Transmittance", NS).text) / 100.0,
    }


def air_changes(path):
    """Per zone the volume weighted mean of the stated `Space/AirChangesPerHour`, the plain mean when a stating space has no volume; zones without a value are absent."""
    root = ElementTree.parse(path).getroot()
    zones = {}
    for space in root.findall("g:Campus/g:Building/g:Space", NS):
        rate = space.findtext("g:AirChangesPerHour", None, NS)
        if rate is not None:
            zones.setdefault(space.get("zoneIdRef"), []).append((float(rate), float(space.findtext("g:Volume", "0", NS))))
    names = {zone.get("id"): zone.findtext("g:Name", None, NS) for zone in root.findall("g:Zone", NS)}
    return {names[zone]: round(sum(r * v for r, v in rows) / sum(v for _, v in rows) if all(v > 0 for _, v in rows) else sum(r for r, _ in rows) / len(rows), 9) for zone, rows in zones.items()}


def main():
    files = {"imperial-two-rooms": FIXTURES / "imperial-two-rooms.xml"}
    files.update({f"bim-{name}": BIM / folder / "gbxml.xml" for name, folder in (("box", "🏠️box"), ("stack", "🧱️stack"), ("zoning", "🏘️zoning"))})
    expected = {name: facts(path) for name, path in files.items()}
    third_party = FIXTURES / "third-party"
    for row in json.loads((third_party / "🔣️.json").read_text())["files"]:
        assert row["source"] and row["licence"], f"{row['name']} needs a source and a licence"
        expected[row["name"]] = facts(third_party / row["file"])
    expected["quantities"] = quantities(files["imperial-two-rooms"])
    expected["airChanges"] = {"air-changes": air_changes(FIXTURES / "air-changes.xml"), "imperial-two-rooms": air_changes(files["imperial-two-rooms"])}
    text = json.dumps(expected, indent=2, sort_keys=True) + "\n"
    target = FIXTURES / "expected.json"
    if "--check" in sys.argv:
        assert target.read_text() == text, "expected.json differs from the independent reading"
    else:
        target.write_text(text)
    print(text)


if __name__ == "__main__":
    main()
