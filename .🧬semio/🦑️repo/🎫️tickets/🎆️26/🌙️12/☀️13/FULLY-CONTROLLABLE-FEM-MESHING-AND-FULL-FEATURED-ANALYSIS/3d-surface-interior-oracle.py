from pathlib import Path
import json
import numpy as np

base = Path('✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/🎞️visual-job/🧪️tests/🔬️unit')
for name in ('surface-export.json', 'surface-export-refined.json'):
    fixture = json.loads((base / name).read_text(encoding='utf-8'))
    points = np.asarray(fixture['outline'] + fixture['hole'] + fixture.get('extraPoints', []), dtype=float)
    triangles = fixture['triangles']
    area = sum(abs(np.linalg.det(np.stack((points[b] - points[a], points[c] - points[a])))) / 2 for a, b, c in triangles)
    assert np.isclose(area, fixture['capArea'])
    counts = [0] * fixture['faces']
    counts[0] = counts[1] = len(triangles)
    for edge in fixture['boundaryEdges']:
        a, b = edge['vertices']
        inside = edge['interiorVertex']
        adjacent = [tri for tri in triangles if a in tri and b in tri]
        assert len(adjacent) == 1 and inside in adjacent[0] and inside not in (a, b)
        a0, b0, i0 = (np.array([*points[index], 0.0]) for index in (a, b, inside))
        a1, b1 = a0 + [0, 0, 1], b0 + [0, 0, 1]
        for tri in ((a0, b0, a1), (b0, b1, a1)):
            normal = np.cross(tri[1] - tri[0], tri[2] - tri[0])
            outward = a0 - i0
            if normal @ outward < 0: normal = -normal
            assert np.linalg.norm(normal) > 0 and normal @ (i0 - a0) < 0
        counts[edge['ordinal'] + 2] += 2
    assert sum(counts) == fixture['triangleCount']
    assert all(counts)
    print(name, 'area', area, 'face triangles', counts)
