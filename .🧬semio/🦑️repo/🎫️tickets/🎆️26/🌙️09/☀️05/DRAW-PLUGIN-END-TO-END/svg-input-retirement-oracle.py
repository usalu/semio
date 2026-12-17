import json
from pathlib import Path
import xml.etree.ElementTree as ET
fixture=json.loads(Path(__file__).with_name("svg-input-retirement.json").read_text(encoding="utf-8"))
for row in fixture["cases"]:
    root=ET.fromstring(row["source"])
    assert root.tag=="svg"
    if row["mode"]=="failure":
        value=root.find("g").attrib["opacity"]
        try: float(value)
        except ValueError: pass
        else: raise AssertionError("invalid opacity accepted")
print("Five SVG source structures and invalid opacity verified")
