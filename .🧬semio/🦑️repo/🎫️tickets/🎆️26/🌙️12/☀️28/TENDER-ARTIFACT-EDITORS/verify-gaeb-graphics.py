import base64
import collections
import json
from pathlib import Path
import subprocess
import xml.etree.ElementTree as ET

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
fixtures = Path("✏️s/🔌️plugins/📑️tender/formats/tests")
data = json.loads((fixtures / "gaeb-graphics.json").read_text())
expected = collections.defaultdict(list)
for image in data["media"]:
    expected[image["position"]].append((image["name"], image["type"], base64.b64decode(image["base64"], validate=True)))
files = list(sorted((generated / "gaeb-graphics").glob("graphics*.x8?")))
assert len(files) == 6
for file in files:
    phase = file.suffix[2:]
    schema = generated / "gaeb-media/34" / f"GAEB_DA_XML_{phase}_3.4_2026-09.xsd"
    subprocess.run(["xmllint", "--nonet", "--noout", "--schema", schema, file], check=True)
    root = ET.parse(file).getroot()
    ns = {"g": f"http://www.gaeb.de/GAEB_DA_XML/DA{phase}/3.4"}
    pictures = {}
    for position, row in enumerate(root.findall(".//g:Item", ns)):
        images = row.findall("./g:Description/g:CompleteText/g:DetailTxt/g:Text/g:Image", ns)
        pictures[position] = [(node.attrib["Name"], node.attrib["Type"], base64.b64decode(node.text, validate=True)) for node in images]
    assert pictures == dict(expected), file
print(f"Verified the publisher XSD, binary payloads, and position assignments in {len(files)} GAEB exports.")
