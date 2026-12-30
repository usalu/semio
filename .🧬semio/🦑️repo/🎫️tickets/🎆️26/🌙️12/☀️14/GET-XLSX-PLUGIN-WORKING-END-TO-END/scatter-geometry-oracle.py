from pathlib import Path
import json
import re
import subprocess
import xml.etree.ElementTree as ET

here = Path(__file__).parent
fixture = json.loads(Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures/scatter-chart.json').read_text())
cases = [(fixture['chart']['xValues'], fixture['chart']['values']), ([5, 5], [-1, 3]), ([-2, 4], [0, 0]), ([-1e100, 1e100], [1e100, -1e100]), ([7], [9])]
outputs = subprocess.check_output([here / '🗑️generated/scatter-check/scatter'], text=True).splitlines()
assert len(outputs) == len(cases)
def fractions(values):
    lo, hi = min(values), max(values)
    project = lambda v: 0.5 if lo == hi else (v - lo) / (hi - lo)
    zero = (0 if lo > 0 else 1 if hi < 0 else 0.5) if lo == hi else max(0, min(1, project(0)))
    return [project(v) for v in values], zero
for (xs, ys), markup in zip(cases, outputs):
    root = ET.fromstring(markup)
    points = root.findall('{http://www.w3.org/2000/svg}circle')
    paths = root.findall('{http://www.w3.org/2000/svg}path')
    assert len(points) == len(xs) and len(paths) == 1
    px, zero_x = fractions(xs)
    py, zero_y = fractions(ys)
    for point, a, b in zip(points, px, py):
        assert abs(float(point.attrib['cx']) - (20 + 280*a)) < 0.001
        assert abs(float(point.attrib['cy']) - (140 - 120*b)) < 0.001
    expected_axes = (20 + 280*zero_x, 140 - 120*zero_y)
    match = re.fullmatch(r'M([-\d.]+) 20 V140 M20 ([-\d.]+) H300', paths[0].attrib['d'])
    assert match and all(abs(float(a) - b) < 0.001 for a, b in zip(match.groups(), expected_axes))
    assert 'NaN' not in markup and 'inf' not in markup
print('Python XML/arithmetic verified paired axes, constant axes, zero crossings and extremes')
