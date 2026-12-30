import json
from pathlib import Path
import re
import sys
from urllib.parse import unquote
import xml.etree.ElementTree as ET


folder = Path(sys.argv[1])
fixture_path = Path(sys.argv[2])
fixture = json.loads(fixture_path.read_text(encoding="utf-8"))
source = json.loads((fixture_path.parent / fixture["tender"]).read_text(encoding="utf-8"))


def name(node):
    return node.tag.rsplit("}", 1)[-1]


def fields(root, name_to_match):
    return [node.text for node in root.iter() if name(node) == name_to_match]


for phase in fixture["phases"]:
    namespace = f"http://www.gaeb.de/GAEB_DA_XML/DA{phase['phase']}/3.4"
    priced = ET.parse(folder / phase["file"]).getroot()
    assert priced.tag == f"{{{namespace}}}GAEB"
    assert fields(priced, "DP") == [phase["phase"]]
    assert [float(value) for value in fields(priced, "UP")] == [row["price"] for row in source["items"] if row["kind"] == "item"]
    unpriced = folder / f"unpriced.{phase['format']}"
    tree = ET.parse(unpriced).getroot()
    assert tree.tag == priced.tag
    assert fields(tree, "Qty") == fields(priced, "Qty")
    assert fields(tree, "QU") == fields(priced, "QU")
    assert all(name(node) not in {"UP", "IT", "Totals", "VAT"} for node in tree.iter())
    match = re.search(r"<!--semio-tender-v2:([^\r\n]+)-->", unpriced.read_text(encoding="utf-8"))
    supplement = json.loads(unquote(match.group(1)))
    assert "tax" not in supplement.get("project", {})
    assert all("price" not in patch for _, patch in supplement.get("rows", []))

catalog = ET.parse(folder / "catalog-mean.x80").getroot()
assert fields(catalog, "UPAvg") == [str(fixture["catalogAverage"])]
assert not fields(ET.parse(folder / "catalog-no-bill.x80").getroot(), "BoQ")
print("ElementTree verified phase namespaces, native prices, and redacted companion records.")
