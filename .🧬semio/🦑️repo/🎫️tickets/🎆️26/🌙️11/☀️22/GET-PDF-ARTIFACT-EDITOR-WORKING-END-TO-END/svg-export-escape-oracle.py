import json
import pathlib
import unicodedata
from xml.etree import ElementTree
from xml.sax.saxutils import escape

vectors = json.loads(pathlib.Path(__file__).with_name("svg-export-escape-vectors.json").read_text())
for case in vectors:
    cleaned = "".join(c for c in case["input"] if unicodedata.category(c) != "Cc" and ord(c) not in [0xFFFE, 0xFFFF])
    escaped = escape(cleaned, {'"': "&quot;"})
    assert escaped == case["expected"]
    root = ElementTree.fromstring(f'<svg><text>{escaped}</text><image href="{escaped}"/></svg>')
    assert root[0].text == root[1].attrib["href"] == cleaned
    print(len(cleaned), len(escaped))
