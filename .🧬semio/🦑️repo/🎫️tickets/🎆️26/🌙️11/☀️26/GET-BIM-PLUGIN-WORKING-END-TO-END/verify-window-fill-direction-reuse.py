"""🪟️ Check source-ordered fill direction and axis reuse against IFC captures."""
import hashlib, json
from pathlib import Path
import ifcopenshell
root = Path(__file__).parent
cases = json.loads((root / 'ifc-window-fill-direction-reuse-vectors.json').read_text())['cases']
captures = json.loads((root / 'ground-bay-history.vectors.json').read_text())['captures']
for capture in captures:
    path = root / capture['path']
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture['sha256']
    model = ifcopenshell.open(str(path))
    for case in cases:
        relation = model.by_id(case['void'])
        assert relation.RelatedOpeningElement.Tag == case['opening']
        place = model.by_id(case['placement'])
        assert place.PlacementRelTo.id() == case['parent']
        axis = place.RelativePlacement
        assert (axis.id(), axis.Axis.id(), axis.RefDirection.id()) == (case['axis'], case['axisDirection'], case['refDirection'])
        if case['opening'] != 'o-b-light-n1': assert case['placement'] == case['void'] + 1 and axis.id() < case['void']
    assert cases[0]['axis'] > cases[0]['void']
    print(capture['path'], 'window fill reuse passed')
