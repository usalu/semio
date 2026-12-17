import json
from pathlib import Path
import xml.etree.ElementTree as ET
row=json.loads(Path(__file__).with_name("svg-cursor-allocation.json").read_text(encoding="utf-8"))
root=ET.fromstring(row["source"])
assert root.tag=="svg" and [node.tag for node in root.iter()]==["svg","g"]
assert root.find("g").text=="abc"
print("Independent XML fixture oracle passed")
