"""🚪️ Verify the first authored fill against pinned IFC with IfcOpenShell."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).parent
v = json.loads((root / 'first-door-fill-vectors.json').read_text())
captures = json.loads((root / 'ground-bay-history.vectors.json').read_text())['captures']

def close(a, b):
    assert len(a) == len(b) and all(abs(x-y) < 1e-9 for x, y in zip(a, b))

for capture in captures:
    path = root / capture['path']
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture['sha256']
    m = ifcopenshell.open(str(path))
    close(m.by_id(936).DirectionRatios, v['direction'])
    place = m.by_id(938)
    assert place.PlacementRelTo.id() == 928 and place.RelativePlacement.id() == 937
    close(place.RelativePlacement.Axis.DirectionRatios, v['openingAxis'])
    close(place.RelativePlacement.RefDirection.DirectionRatios, v['direction'])
    for number, expected in zip([939,940,941,942,944,945,946,947], v['frameOuter'] + v['frameInner']):
        close(m.by_id(number).Coordinates, expected)
    frame = m.by_id(952); leaf = m.by_id(958)
    assert frame.SweptArea.id() == 949 and abs(frame.Depth - v['frameDepth']) < 1e-9
    close(frame.Position.Location.Coordinates, v['framePosition'])
    close(leaf.Position.Location.Coordinates, v['leafPosition'])
    assert abs(leaf.Depth - v['leafDepth']) < 1e-9
    profile = leaf.SweptArea
    close(profile.Position.Location.Coordinates, v['leafCenter'])
    close([profile.XDim, profile.YDim], v['leafSize'])
    print(capture['path'], 'door fill matched')
