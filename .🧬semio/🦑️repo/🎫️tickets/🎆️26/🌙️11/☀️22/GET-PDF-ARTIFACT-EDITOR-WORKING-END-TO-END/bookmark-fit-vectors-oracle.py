"""📐 Independently check native fit vectors with MuPDF geometry."""
import json
from pathlib import Path
import fitz

root = Path.cwd()
fixture = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/🧭️navigation/🧪️rotated-fit.json'
data = json.loads(fixture.read_text())
box = fitz.Rect(*data['media'])
for case in data['cases']:
    rotation, kind, coordinate = case['rotation'], case['kind'], case['coordinate']
    matrix = fitz.Matrix(1, -1) * fitz.Matrix(rotation)
    outer = box * matrix
    matrix = matrix * fitz.Matrix(1, 0, 0, 1, -outer.x0, -outer.y0)
    width, height = outer.width, outer.height
    quarter = rotation % 180 == 90
    if kind in ('fitH', 'fitBH'):
        y = height / 2 if coordinate is None else (fitz.Point(box.x0, coordinate) * matrix).y
        if kind == 'fitH' and coordinate is not None and quarter:
            x = (fitz.Point(box.x0, coordinate) * matrix).x
            bounds, pin = [x, height / 2, x + width, height / 2], [True, False]
        else:
            bounds, pin = [0, y, width, y], [False, coordinate is not None]
    else:
        x = width / 2 if coordinate is None else (fitz.Point(coordinate, box.y1) * matrix).x
        if kind == 'fitV' and coordinate is not None and quarter:
            y = (fitz.Point(coordinate, box.y1) * matrix).y
            bounds, pin = [width / 2, y, width / 2, y + height], [False, True]
        else:
            bounds, pin = [x, 0, x, height], [coordinate is not None, False]
    assert case['bounds'] == bounds and case['pin'] == pin, case
print(f"{len(data['cases'])} native vectors agree with independent MuPDF affine geometry")
