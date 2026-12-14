"""🪟 Check the next House IFC4 opening authoring frontier against two IFC captures."""
import hashlib
import json
from pathlib import Path
import sys
import ifcopenshell

ticket = Path(__file__).parent
vectors = json.loads((ticket / "house-ground-next-windows-1356.json").read_text())
source = Path(json.loads((ticket / "remaining-ceiling-vectors.json").read_text())["source"])
assert hashlib.sha256(source.read_bytes()).hexdigest() == "739888a95a3e846ebf2c05f64c93d4daf098527bfcff26eb01f72a4d69c15a7b"
house = json.loads(source.read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
for capture in captures:
    path = ticket / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    model = ifcopenshell.open(str(path))
    assert model.schema == "IFC4"
    for ordinal, opening, host_ordinal, host, occurrence, first in vectors:
        record = house["openings"][opening]
        assert sorted(house["openings"])[ordinal] == opening
        assert sorted(house["walls"])[host_ordinal] == host
        assert record["host"] == host and house["walls"][host]["phase"] == "New"
        kind = house["window_types"][record["kind"]["Window"]["window_type"]]
        assert (kind["u_value"], kind["frame_fraction"], kind["g_value"]) == (0.95, 0.25, 0.5)
        window = model.by_id(occurrence)
        assert window.is_a("IfcWindow") and window.Tag == opening
        marker, pset, relation = (model.by_id(first + slot) for slot in range(3))
        assert marker.Name == "DerivedRows"
        assert marker.NominalValue.wrappedValue.split(",") == [
            "Pset_WindowCommon.ThermalTransmittance",
            "Pset_WindowCommon.GlazingAreaFraction",
            "Pset_DoorWindowGlazingType.SolarHeatGainTransmittance",
        ]
        assert pset.Name == "Semio_Authoring" and pset.HasProperties == (marker,)
        assert relation.RelatedObjects == (window,) and relation.RelatingPropertyDefinition == pset

if len(sys.argv) > 1:
    fixture = Path(sys.argv[1]).read_text()
    assert fixture.count("let mut cellar_window_phase=") == 1, "duplicate window ordinal 10 after entry door"
    assert fixture.count("retire_sweep_states!(cellar_window_authoring,cellar_window_thermal,cellar_window_phase);") == 1
    assert "IfcNewWindowAuthoringPredecessor::Door(entry_door_authoring.as_ref().unwrap())" in fixture
    for ordinal, _, host_ordinal, _, _, first in vectors:
        assert f"({ordinal},{host_ordinal},{first})" in fixture
print(f"{len(captures)} IFC4 captures × {len(vectors)} hosted authoring groups")
