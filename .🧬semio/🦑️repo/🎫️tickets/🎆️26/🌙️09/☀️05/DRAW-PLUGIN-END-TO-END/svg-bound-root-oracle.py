import json
from pathlib import Path
import xml.etree.ElementTree as ET
fixture=json.loads(Path(__file__).with_name("svg-bound-root-retirement.json").read_text(encoding="utf-8"))
source="<svg>"+"<g>"*fixture["depth"]+"<rect/>"*fixture["siblings"]+"</g>"*fixture["depth"]+"</svg>"
root=ET.fromstring(source)
assert sum(1 for node in root.iter() if node.tag=="g")==fixture["depth"]
assert sum(1 for node in root.iter() if node.tag=="rect")==fixture["siblings"]
print("Independent SVG tree fixture oracle passed")
