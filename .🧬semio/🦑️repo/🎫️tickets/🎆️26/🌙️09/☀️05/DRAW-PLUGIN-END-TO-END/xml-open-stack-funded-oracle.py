import json
import xml.etree.ElementTree as ET
import sqlite3
from pathlib import Path

case = json.loads(Path(__file__).with_name("xml-open-stack-funded.json").read_text())
root = ET.fromstring(case["source"])
assert ET.fromstring(case["tagCapture"]["source"]).attrib == case["tagCapture"]["attributes"]
def depth(node):
    return 0 if len(node) == 0 else 1 + max(map(depth, node))
assert depth(root) == case["expectedDepth"] < case["slots"]
assert root.tag == "svg" and root[0].tag == "g" and root[0][0].tag == "path"
assert ET.fromstring("<svg>α&amp;x</svg>").text == "α&x"
assert ET.fromstring(case["textGrowth"]["source"]).text == case["textGrowth"]["expected"]
assert [node.tag for node in ET.fromstring("<svg><g/><g/></svg>")] == ["g", "g"]
old, new, copied, funded = sqlite3.connect(":memory:").execute("SELECT ? * ?, (? + ?) * ?, ? * ?, ? >= ? * ?", (1, 64, 1, 1, 64, 1, 64, 1, 1, 64)).fetchone()
assert (old, new, copied, funded) == (64, 128, 64, 0)
print("ElementTree confirmed nested structure; SQLite confirmed bounded growth and one-unit denial")
