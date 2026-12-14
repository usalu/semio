"""🪟️ Verify the first straight-window shape and definition in both captured IFCs."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).parent
captures = json.loads((root / 'ground-bay-history.vectors.json').read_text())['captures']

def check(m):
    body = m.by_id(968); definition = m.by_id(969); opening = m.by_id(970)
    assert body.is_a('IfcShapeRepresentation') and body.ContextOfItems.id() == 5
    assert body.RepresentationIdentifier == 'Body' and body.RepresentationType == 'SweptSolid'
    assert [item.id() for item in body.Items] == [967]
    assert definition.is_a('IfcProductDefinitionShape') and [item.id() for item in definition.Representations] == [968]
    assert opening.is_a('IfcOpeningElement') and opening.Representation.id() == 969

for capture in captures:
    path = root / capture['path']; assert hashlib.sha256(path.read_bytes()).hexdigest() == capture['sha256']
    m = ifcopenshell.open(str(path)); check(m)
    body = m.by_id(968); old = body.Items; body.Items = (m.by_id(931),)
    try:
        check(m)
    except AssertionError:
        pass
    else:
        raise AssertionError('foreign shape item accepted')
    body.Items = old; check(m)
    print(capture['path'], 'straight opening shape and negative item passed')
