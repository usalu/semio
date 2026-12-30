import math
import subprocess
import sys
import xml.etree.ElementTree as ET

lines = subprocess.check_output([sys.argv[1]], text=True).splitlines()
pie, full, ring, area, scatter = [ET.fromstring(line) for line in lines]
ns = "{http://www.w3.org/2000/svg}"
assert len(pie.findall(ns + "path")) == 3
assert len(full.findall(ns + "path")) == 1
assert full[0].attrib["d"].count(" A60 60 ") == 2
assert len(ring.findall(ns + "path")) == 3
assert float(ring.find(ns + "circle").attrib["r"]) == 36
assert len(area.findall(ns + "path")) == 1
points = scatter.findall(ns + "circle")
expected = [(20, 20), (20 + 280 * 12 / 110, 140), (300, 80)]
assert len(points) == len(expected)
for point, (x, y) in zip(points, expected):
    assert math.isclose(float(point.attrib["cx"]), x, abs_tol=0.001)
    assert math.isclose(float(point.attrib["cy"]), y, abs_tol=0.001)
print("chart geometry oracle passed")
