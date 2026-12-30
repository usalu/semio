from pathlib import Path
import json
import math
import re
import subprocess
import xml.etree.ElementTree as ET

here = Path(__file__).parent
fixture = json.loads(Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures/pie-chart.json').read_text())
outputs = subprocess.check_output([here / '🗑️generated/find-check/pie'], text=True).splitlines()
root = ET.fromstring(outputs[0])
paths = root.findall('{http://www.w3.org/2000/svg}path')
assert len(paths) == len(fixture['fractions'])
angle = -math.pi / 2
for path, fraction in zip(paths, fixture['fractions']):
    data = path.attrib['d']
    start = re.search(r'L([-\d.]+) ([-\d.]+)', data)
    ends = re.findall(r'A60 60 0 0 1 ([-\d.]+) ([-\d.]+)', data)
    assert start and ends
    end_angle = angle + math.tau * fraction
    expected = [(160 + 60 * math.cos(angle), 80 + 60 * math.sin(angle)), (160 + 60 * math.cos(end_angle), 80 + 60 * math.sin(end_angle))]
    actual = [tuple(map(float, start.groups())), tuple(map(float, ends[-1]))]
    for observed, wanted in zip(actual, expected):
        assert all(abs(a - b) < 0.001 for a, b in zip(observed, wanted)), (observed, wanted)
    angle = end_angle
single = ET.fromstring(outputs[1])
assert len(single.findall('{http://www.w3.org/2000/svg}circle')) == 1
assert not single.findall('{http://www.w3.org/2000/svg}path')
assert all('NaN' not in value and 'inf' not in value for value in outputs)
ET.fromstring(outputs[2])
print('Python XML/trigonometry verified pie wedges, a full circle, and finite extreme geometry')
