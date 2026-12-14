"""🪟️ Verify the first authored window fill in both captured IFC exports."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).parent
v = json.loads((root / 'first-window-fill-vectors.json').read_text())
captures = json.loads((root / 'ground-bay-history.vectors.json').read_text())['captures']
snapshot = json.loads(Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json').read_text())
opening = snapshot['openings'][v['opening']]
type_row = snapshot['window_types'][v['windowType']]
assert sorted(snapshot['openings'])[v['openingOrdinal']] == v['opening']
assert sorted(snapshot['walls'])[v['hostOrdinal']] == v['host']
assert sorted(snapshot['window_types'])[v['windowTypeOrdinal']] == v['windowType']
assert opening['host'] == v['host'] and opening['kind']['Window']['window_type'] == v['windowType']
assert opening['flip_facing'] == v['source']['flipFacing'] and opening['flip_hand'] == v['source']['flipHand']
for key, field in [('width','width'), ('height','height'), ('sill','sill'), ('frame_width','frameWidth'), ('frame_depth','frameDepth'), ('panes','panes')]:
    assert type_row[key] == v['source'][field]

def close(a, b):
    assert len(a) == len(b) and all(abs(x-y) < 1e-9 for x, y in zip(a, b))

def check(m):
    close(m.by_id(972).DirectionRatios, v['axis'])
    close(m.by_id(973).DirectionRatios, v['direction'])
    place = m.by_id(975)
    assert place.PlacementRelTo.id() == 965 and place.RelativePlacement.id() == 974
    close(place.RelativePlacement.Axis.DirectionRatios, v['axis'])
    close(place.RelativePlacement.RefDirection.DirectionRatios, v['direction'])
    for number, expected in zip([976,977,978,979,981,982,983,984], v['frameOuter'] + v['frameInner']):
        close(m.by_id(number).Coordinates, expected)
    outer = m.by_id(980)
    inner = m.by_id(985)
    profile = m.by_id(986)
    assert place.RelativePlacement.Location.id() == 1
    assert place.RelativePlacement.Axis.id() == 972
    assert place.RelativePlacement.RefDirection.id() == 973
    assert outer.is_a('IfcPolyline') and tuple(point.id() for point in outer.Points) == (976, 977, 978, 979, 976)
    assert inner.is_a('IfcPolyline') and tuple(point.id() for point in inner.Points) == (981, 982, 983, 984, 981)
    assert profile.is_a('IfcArbitraryProfileDefWithVoids')
    assert profile.OuterCurve == outer and tuple(profile.InnerCurves) == (inner,)
    frame = m.by_id(987); glazing = m.by_id(993)
    assert frame.SweptArea.id() == 986 and frame.Position.id() == 951
    assert abs(frame.Depth - v['frameDepth']) < 1e-9
    close(frame.Position.Location.Coordinates, v['framePosition'])
    close(glazing.Position.Location.Coordinates, v['glazingPosition'])
    assert abs(glazing.Depth - v['glazingDepth']) < 1e-9
    panel = glazing.SweptArea
    close(panel.Position.Location.Coordinates, v['glazingCenter'])
    close([panel.XDim, panel.YDim], v['glazingSize'])
    assert frame.is_a('IfcExtrudedAreaSolid') and glazing.is_a('IfcExtrudedAreaSolid')
    assert frame.ExtrudedDirection.id() == 522 and glazing.ExtrudedDirection == frame.ExtrudedDirection
    assert list(frame.ExtrudedDirection.DirectionRatios) == [0.0, 0.0, 1.0]
    assert panel.id() == 990 and panel.Position.id() == 989 and panel.Position.Location.id() == 988
    assert glazing.Position.id() == 992 and glazing.Position.Location.id() == 991
    window = m.by_id(996)
    assert window.is_a('IfcWindow') and window.Tag == v['opening'] and window.ObjectPlacement == place
    assert window.PartitioningType == 'DOUBLE_PANEL_VERTICAL'
    close([window.OverallWidth, window.OverallHeight], [type_row['width'], type_row['height']])
    assert window.Representation.id() == 995
    rep, = window.Representation.Representations
    assert rep.id() == 994 and rep.RepresentationIdentifier == 'Body' and rep.RepresentationType == 'SweptSolid'
    assert list(rep.Items) == [frame, glazing]
    assert abs(panel.XDim - (type_row['width'] - 2 * type_row['frame_width'])) < 1e-9
    assert abs(panel.YDim - (type_row['height'] - 2 * type_row['frame_width'])) < 1e-9
    assert m.by_id(997).RelatingOpeningElement.id() == 970 and m.by_id(997).RelatedBuildingElement.id() == 996

def check_successor(model):
    profile = model.by_id(1010)
    outer, inner = model.by_id(1008), model.by_id(1009)
    assert profile.OuterCurve == outer and tuple(profile.InnerCurves) == (inner,)
    assert tuple(outer.Points) == tuple(model.by_id(980).Points)
    assert tuple(inner.Points) == tuple(model.by_id(985).Points)
    frame, glazing = model.by_id(1011), model.by_id(1013)
    assert frame.SweptArea == profile and frame.Position == model.by_id(987).Position
    assert glazing.SweptArea.id() == 1012 and glazing.SweptArea.Position == model.by_id(990).Position
    assert glazing.Position == model.by_id(993).Position
    window = model.by_id(1016)
    assert window.ObjectPlacement.PlacementRelTo.id() == 1000
    assert window.ObjectPlacement.RelativePlacement == model.by_id(975).RelativePlacement
    body, = window.Representation.Representations
    assert tuple(body.Items) == (frame, glazing)
    assert model.by_id(1017).RelatedBuildingElement == window


def rejected(checker, model, item, attr, wrong):
    original = getattr(item, attr)
    setattr(item, attr, wrong)
    try:
        checker(model)
    except AssertionError:
        pass
    else:
        raise AssertionError(f'negative mutation {item.id()}.{attr} accepted')
    finally:
        setattr(item, attr, original)


for capture in captures:
    path = root / capture['path']
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture['sha256']
    model = ifcopenshell.open(str(path))
    check(model)
    check_successor(model)
    rejected(check, model, model.by_id(990), 'XDim', model.by_id(990).XDim + 0.1)
    rejected(check, model, model.by_id(986), 'InnerCurves', (model.by_id(980),))
    rejected(check, model, model.by_id(994), 'Items', tuple(reversed(model.by_id(994).Items)))
    rejected(check_successor, model, model.by_id(1009), 'Points', model.by_id(980).Points)
    check(model)
    check_successor(model)
    print(capture['path'], 'window fill, successor reuse, and four negative cases passed')
