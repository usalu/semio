"""🪜 Verify deterministic stair root identifiers with the buildingSMART encoder."""
import hashlib
import json
import math
from pathlib import Path

import ifcopenshell
from ifcopenshell import guid

ticket = Path(__file__).parent
rows = json.loads((ticket / "house-stair-root-vectors.json").read_text())
occurrences = json.loads((ticket / "house-stair-railing-occurrence-vectors.json").read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
mask = (1 << 64) - 1


def fnv(data, seed):
    for byte in data:
        seed = ((seed ^ byte) * 0x100000001B3) & mask
    return seed


def mix(value):
    value = ((value ^ (value >> 30)) * 0xBF58476D1CE4E5B9) & mask
    value = ((value ^ (value >> 27)) * 0x94D049BB133111EB) & mask
    return value ^ (value >> 31)


def encode(high_key, low_key):
    high = mix(fnv(high_key, 0xCBF29CE484222325))
    rotated = ((high << 17) & mask) | (high >> 47)
    low = mix(fnv(low_key, 0x84222325CBF29CE4) ^ rotated)
    return guid.compress(f"{high:016x}{low:016x}")


for capture in captures:
    path = ticket / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(path))
    for case in rows:
        key = case["key"].encode()
        canonical = b"IFCSTAIR:" + key
        stair = model.by_id(case["id"])
        assert stair.is_a("IfcStair") and stair.Tag == case["key"]
        assert stair.ObjectPlacement.id() == case["placement"]
        assert stair.Name == case["label"] and stair.PredefinedType == case["kind"]
        assert stair.GlobalId == case["guid"] == encode(canonical, canonical)
        assert encode(canonical, b"IFCROOF:" + key) != stair.GlobalId

    house_path = json.loads((ticket / "remaining-ceiling-vectors.json").read_text())["source"]
    house = json.loads(Path(house_path).read_text())
    main = house["stairs"]["sr-main"]
    assert "UTurn" in main["flight"]
    rise = house["storeys"][main["storey"]]["height"] + main["top"]["StoreyTop"]["offset"]
    count = math.ceil(rise / main["max_riser"] - 1e-9)
    first = (count + 1) // 2
    riser_height = rise / count
    tread = max(0.62 - 2 * riser_height, main["min_tread"], 0)
    for index, (row, risers) in enumerate([(2076, first), (2082, count - first)]):
        flight = model.by_id(row)
        assert flight.is_a("IfcStairFlight") and flight.Tag == f"sr-main:flight{index}"
        assert (flight.NumberOfRisers, flight.NumberOfTreads) == (risers, risers - 1)
        assert math.isclose(flight.RiserHeight, riser_height, abs_tol=1e-9)
        assert math.isclose(flight.TreadLength, tread, abs_tol=1e-9)
        assert flight.ObjectPlacement.PlacementRelTo == model.by_id(488)

    for case in occurrences:
        product = model.by_id(case["id"])
        key = (case["prefix"] + ":" + case["tag"]).encode()
        assert product.is_a(case["entity"]) and product.Tag == case["tag"]
        assert product.Name == case["label"] and product.PredefinedType == case["kind"]
        assert product.GlobalId == case["guid"] == encode(key, key)
        assert product.ObjectPlacement.id() == case["id"] - 1
        assert product.ObjectPlacement.PlacementRelTo.id() == case["storey"]
        assert product.ObjectPlacement.RelativePlacement.id() == 2
        representation, = product.Representation.Representations
        mesh, = representation.Items
        assert representation.RepresentationType == "Tessellation"
        assert mesh.is_a("IfcTriangulatedFaceSet")
        assert len(mesh.Coordinates.CoordList) == case["points"] and len(mesh.CoordIndex) == case["faces"]
    for row, parent, children in [(4127, 2070, [2076, 2082, 2088]), (4128, 2094, [2100]), (4129, 2106, [2112])]:
        relationship = model.by_id(row)
        assert relationship.is_a("IfcRelAggregates") and relationship.RelatingObject.id() == parent
        assert [child.id() for child in relationship.RelatedObjects] == children
    print(capture["path"], "stair roots, flight dimensions, tessellated occurrences and inverse relationships passed")
