"""Independent reading of `openings.epJSON` with Python's JSON parser: writes `openings.json`, `--check` fails on drift."""
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent


def main():
    document = json.loads((HERE / "openings.epJSON").read_text())
    surfaces = document["BuildingSurface:Detailed"]
    openings = document["FenestrationSurface:Detailed"]
    doors, windows, mirrored = {}, {}, []
    for name, fields in openings.items():
        if name.endswith(" (other side)"):
            assert openings[fields["outside_boundary_condition_object"]]["outside_boundary_condition_object"] == name
            mirrored.append(name)
            continue
        points = [[fields[f"vertex_{n}_{a}_coordinate"] for a in "xyz"] for n in range(1, 5)]
        spans = [max(p[i] for p in points) - min(p[i] for p in points) for i in range(3)]
        base = min(v["vertex_z_coordinate"] for v in surfaces[fields["building_surface_name"]]["vertices"])
        row = {"surface": fields["building_surface_name"], "areaM2": round(max(spans[0], spans[1]) * spans[2], 6), "heightM": round(spans[2], 6), "sillM": round(min(p[2] for p in points) - base, 6)}
        if fields["surface_type"] == "Window":
            windows[name] = row
        else:
            doors[name] = {**row, "construction": fields["construction_name"], "glazed": fields["surface_type"] == "GlassDoor"}
    text = json.dumps({"doors": doors, "windows": windows, "mirrored": mirrored}, indent=2, sort_keys=True) + "\n"
    target = HERE / "openings.json"
    if "--check" in sys.argv:
        assert target.read_text() == text, "openings.json differs from the independent reading"
    else:
        target.write_text(text)
    print(text)


if __name__ == "__main__":
    main()
