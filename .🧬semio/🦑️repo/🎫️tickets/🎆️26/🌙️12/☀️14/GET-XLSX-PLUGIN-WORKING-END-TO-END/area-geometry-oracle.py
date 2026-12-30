from pathlib import Path
import json
import re
import subprocess
import xml.etree.ElementTree as ET

here = Path(__file__).parent
fixture = json.loads(Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures/area-chart.json').read_text())
cases = [fixture['chart']['values'], [2, 4], [-4, -2], [0, 0], [-1e100, 1e100]]
outputs = subprocess.check_output([here / '🗑️generated/area-check/area'], text=True).splitlines()
assert len(outputs) == len(cases)
for values, markup in zip(cases, outputs):
    root = ET.fromstring(markup)
    paths = root.findall('{http://www.w3.org/2000/svg}path')
    assert len(paths) == 1 and paths[0].attrib['fill'] == '#1769aa'
    low, high = min(0, *values), max(0, *values)
    span = high - low or 1
    y = lambda value: 140 - (value - low) / span * 120
    baseline = y(0)
    assert abs(float(root.attrib['data-baseline']) - baseline) < 0.001
    points = [(float(x), float(y)) for x, y in re.findall(r'[ML]([-\d.]+) ([-\d.]+)', paths[0].attrib['d'])]
    expected = [(20, baseline)] + [(20 + 280 * i / (len(values)-1), y(value)) for i, value in enumerate(values)] + [(300, baseline)]
    assert len(points) == len(expected)
    for observed, wanted in zip(points, expected):
        assert all(abs(a - b) < 0.001 for a, b in zip(observed, wanted)), (values, observed, wanted)
    assert paths[0].attrib['d'].endswith(' Z') and 'NaN' not in markup and 'inf' not in markup
print('Python XML/arithmetic verified mixed, positive, negative, zero and extreme area geometry')
