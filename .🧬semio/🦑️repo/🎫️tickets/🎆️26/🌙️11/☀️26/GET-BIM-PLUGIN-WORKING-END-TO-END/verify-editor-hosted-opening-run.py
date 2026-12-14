import json
from pathlib import Path
import ifcopenshell

ticket = Path(__file__).parent
expected = json.loads((ticket / "editor-hosted-opening-run.vectors.json").read_text())
captures = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
source = json.loads(Path(expected["snapshot"]).read_text())["openings"]
authored = sorted(source.items())
baseline = None
for capture in captures:
    model = ifcopenshell.open(str(ticket / capture["path"]))
    openings = sorted(model.by_type("IfcOpeningElement"), key=lambda opening: opening.id())
    assert len(openings) == len(authored) == expected["extent"]
    rows = []
    for (tag, opening_source), opening in zip(authored, openings):
        assert opening.Tag == tag, tag
        (void,) = opening.VoidsElements
        assert void.RelatingBuildingElement.Tag == opening_source["host"], tag
        occupied = opening_source["kind"]
        kind = occupied if isinstance(occupied, str) else next(iter(occupied))
        fillings = list(opening.HasFillings)
        if kind == "Void":
            assert not fillings, tag
        else:
            assert len(fillings) == 1 and fillings[0].RelatedBuildingElement.is_a(f"Ifc{kind}"), tag
        rows.append([opening.id(), void.id(), fillings[0].RelatedBuildingElement.id() if fillings else None, fillings[0].id() if fillings else None])
    for ordinal, expected_row in expected["checkpoints"].items():
        assert rows[int(ordinal)] == expected_row
    assert sum(row[3] is not None for row in rows) == expected["filled"]
    if baseline is not None:
        assert rows == baseline
    baseline = rows
print(f"{expected['extent']} ordered authored openings and {expected['filled']} fills matched in {len(captures)} retained IFC captures")
