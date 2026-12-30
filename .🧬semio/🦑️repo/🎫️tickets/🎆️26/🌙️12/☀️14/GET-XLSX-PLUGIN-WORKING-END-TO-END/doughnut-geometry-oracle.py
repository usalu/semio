from pathlib import Path
import json
import math
import re
import subprocess
import xml.etree.ElementTree as ET

here = Path(__file__).parent
fixture = json.loads(Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures/doughnut-chart.json').read_text())
outputs = subprocess.check_output([here / '🗑️generated/doughnut-check/doughnut'], text=True).splitlines()
for hole, markup in zip([1, 10, 60, 90], outputs):
    root = ET.fromstring(markup)
    paths = root.findall('{http://www.w3.org/2000/svg}path')
    circles = root.findall('{http://www.w3.org/2000/svg}circle')
    assert len(paths) == len(fixture['fractions']) and len(circles) == 1
    assert circles[0].attrib['fill'] == 'white'
    assert abs(float(circles[0].attrib['r']) - 60 * hole / 100) < 0.001
    angle = -math.pi / 2
    for path, fraction in zip(paths, fixture['fractions']):
        start = re.search(r'L([-\d.]+) ([-\d.]+)', path.attrib['d'])
        ends = re.findall(r'A60 60 0 0 1 ([-\d.]+) ([-\d.]+)', path.attrib['d'])
        assert start and ends
        end_angle = angle + math.tau * fraction
        expected = [(160 + 60 * math.cos(angle), 80 + 60 * math.sin(angle)), (160 + 60 * math.cos(end_angle), 80 + 60 * math.sin(end_angle))]
        for actual, wanted in zip([tuple(map(float, start.groups())), tuple(map(float, ends[-1]))], expected):
            assert all(abs(a - b) < 0.001 for a, b in zip(actual, wanted)), (actual, wanted)
        angle = end_angle
    assert 'NaN' not in markup and 'inf' not in markup
print('Python XML/trigonometry verified wedges and four hole radii')
