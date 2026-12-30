import json
from pathlib import Path
import sys
import xml.etree.ElementTree as ET


folder = Path(sys.argv[1])
fixture = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))


def name(node):
    return node.tag.rsplit("}", 1)[-1]


def gaeb_rows(node, path=()):
    for child in node:
        kind = name(child)
        position = child.attrib.get("RNoPart", "")
        identity = child.attrib.get("ID", "")
        if kind == "BoQCtgy":
            yield identity, ".".join((*path, position))
            yield from gaeb_rows(child, (*path, position))
        elif kind == "Item":
            yield identity, ".".join((*path, position))
        elif kind == "Remark" and not identity.endswith("-section-description"):
            yield identity, ""
        else:
            yield from gaeb_rows(child, path)


for extension in ["x82", "x83"]:
    tree = ET.parse(folder / f"numbered.{extension}")
    rows = list(gaeb_rows(tree.getroot()))
    generated = set(fixture["expected"]["gaebGeneratedIds"])
    observed = [(identity, code) for identity, code in rows if identity not in generated]
    assert [identity for identity, _ in observed] == [row["id"] for row in fixture["rows"]]
    assert [code for _, code in observed] == fixture["expected"]["gaeb"]
    assert [identity for identity, _ in rows if identity in generated] == fixture["expected"]["gaebGeneratedIds"]
    if extension == "x83":
        assert all(name(node) not in {"UP", "IT"} for node in tree.iter())

onorm = ET.parse(folder / "numbered.onlv")
positions = [node.attrib["nr"] for node in onorm.iter() if name(node) == "position"]
assert ["" if code.startswith("NOTE-") else code for code in positions] == fixture["expected"]["onorm"]
print("ElementTree verified native codes, remarks, order, and the unpriced request.")
