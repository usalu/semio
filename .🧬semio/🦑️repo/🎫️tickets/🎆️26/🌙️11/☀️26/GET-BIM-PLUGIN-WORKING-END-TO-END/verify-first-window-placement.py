"""🪟️ Verify the first straight window's reused direction and host placement."""
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).parent
captures = json.loads((root / 'ground-bay-history.vectors.json').read_text())['captures']

def close(a, b):
    assert len(a) == len(b) and all(abs(x-y) < 1e-9 for x, y in zip(a, b))

def check(m):
    point = m.by_id(963); axis = m.by_id(964); placement = m.by_id(965)
    close(point.Coordinates, [7, 8, 1.75])
    assert axis.Location.id() == point.id()
    assert axis.Axis.id() == 522 and axis.RefDirection.id() == 936
    close(axis.Axis.DirectionRatios, [0, 0, 1])
    close(axis.RefDirection.DirectionRatios, [-1, 0, 0])
    assert placement.PlacementRelTo.id() == 641 and placement.RelativePlacement.id() == axis.id()
    assert m.by_id(970).ObjectPlacement.id() == placement.id()

for capture in captures:
    path = root / capture['path']; assert hashlib.sha256(path.read_bytes()).hexdigest() == capture['sha256']
    m = ifcopenshell.open(str(path)); check(m)
    axis = m.by_id(964); old = axis.RefDirection; axis.RefDirection = m.by_id(973)
    try:
        check(m)
    except AssertionError:
        pass
    else:
        raise AssertionError('foreign axis direction accepted')
    axis.RefDirection = old; check(m)
    print(capture['path'], 'window placement and negative direction passed')
