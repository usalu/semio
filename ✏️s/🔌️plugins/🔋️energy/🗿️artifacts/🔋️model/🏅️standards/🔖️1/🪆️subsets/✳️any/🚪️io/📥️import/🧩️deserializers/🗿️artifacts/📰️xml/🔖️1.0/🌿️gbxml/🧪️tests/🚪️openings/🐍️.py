"""Independent reading of `openings.xml` with Python's XML parser: writes `../🧫️fixtures/openings.json`, `--check` fails on drift."""
import json
import sys
import xml.etree.ElementTree as ElementTree
from pathlib import Path

FIXTURES = Path(__file__).resolve().parent.parent / "🧫️fixtures"
NS = {"g": "http://www.gbxml.org/schema"}


def facts(element, base):
    points = [[float(c.text) for c in p.findall("g:Coordinate", NS)] for p in element.findall("g:PlanarGeometry/g:PolyLoop/g:CartesianPoint", NS)]
    spans = [max(p[i] for p in points) - min(p[i] for p in points) for i in range(3)]
    width, height = max(spans[0], spans[1]), spans[2]
    return {"areaM2": round(width * height, 6), "heightM": round(height, 6), "sillM": round(min(p[2] for p in points) - base, 6)}


def main():
    root = ElementTree.parse(FIXTURES / "openings.xml").getroot()
    doors, windows, skipped = {}, {}, []
    for surface in root.findall("g:Campus/g:Surface", NS):
        base = min(float(p.findall("g:Coordinate", NS)[2].text) for p in surface.findall("g:PlanarGeometry/g:PolyLoop/g:CartesianPoint", NS))
        for opening in surface.findall("g:Opening", NS):
            name, kind = opening.findtext("g:Name", None, NS), opening.get("openingType")
            row = {"surface": surface.findtext("g:Name", None, NS), **facts(opening, base)}
            if kind.endswith("Door") and opening.get("windowTypeIdRef") is None:
                u_value = opening.findtext("g:U-value", None, NS)
                if opening.get("constructionIdRef"):
                    row["construction"] = root.find(f"g:Construction[@id='{opening.get('constructionIdRef')}']/g:Name", NS).text
                elif u_value:
                    row["construction"] = f"{name} door"
                    row["resistanceM2KW"] = round(1.0 / float(u_value) - 0.17, 9)
                else:
                    row["construction"] = root.find(f"g:Construction[@id='{surface.get('constructionIdRef')}']/g:Name", NS).text
                doors[name] = row
            elif kind.endswith(("Door", "Window", "Skylight")):
                windows[name] = row
            else:
                skipped.append(name)
    text = json.dumps({"doors": doors, "windows": windows, "skipped": skipped}, indent=2, sort_keys=True) + "\n"
    target = FIXTURES / "openings.json"
    if "--check" in sys.argv:
        assert target.read_text() == text, "openings.json differs from the independent reading"
    else:
        target.write_text(text)
    print(text)


if __name__ == "__main__":
    main()
