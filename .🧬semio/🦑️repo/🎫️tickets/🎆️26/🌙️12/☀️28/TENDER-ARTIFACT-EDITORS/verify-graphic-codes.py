import json
from pathlib import Path
from xml.dom import minidom

root = Path(__file__).parent
generated = root / "🗑️generated/graphic-codes"
fixtures = Path("✏️s/🔌️plugins/📑️tender/formats/tests")
expected = json.loads((fixtures / "graphic-codes.json").read_text())

def walk_ancestors(node):
    parent = node.parentNode
    while parent.nodeType == parent.ELEMENT_NODE:
        yield parent
        parent = parent.parentNode

gaeb = minidom.parse(str(generated / "indexed.x83"))
for image in [*gaeb.getElementsByTagName("Image"), *gaeb.getElementsByTagName("image")]:
    path = reversed([ancestor for ancestor in walk_ancestors(image) if ancestor.localName in ("BoQCtgy", "Item")])
    parts = []
    for element in path:
        parts.append(element.getAttribute("RNoPart"))
        if element.hasAttribute("RNoIndex"):
            parts.append(element.getAttribute("RNoIndex"))
    assert ".".join(parts) == expected["gaeb"]["indexedCode"]

quantity = minidom.parse(str(generated / "referenced.x31"))
references = [row for row in quantity.getElementsByTagName("QTakeoff") if row.getAttribute("Row")[11:74].strip() == "#Bild Plan.pdf"]
assert [next(parent for parent in walk_ancestors(row) if parent.localName == "Item").getAttribute("RNoPart") for row in references] == expected["quantity"]["codes"]

for filename, key in [("linked.onlv", "codes"), ("split.onlv", "splitCodes")]:
    source = minidom.parse(str(generated / filename))
    codes = {}
    for link in source.getElementsByTagName("grafiklink"):
        if link.getAttribute("linkid") != expected["onorm"]["firstGraphic"]:
            continue
        position = next((p for p in walk_ancestors(link) if p.localName == "pos-eigenschaften"), None)
        if position is None or not any(c.localName in ("einheit", "lvmenge") for c in position.childNodes):
            continue
        ordinary = ("hg", "og", "lg", "ulg", "position", "grundtextnr")
        structural = reversed([p for p in walk_ancestors(position) if p.localName in ordinary or p.localName in ("folgeposition", "ungeteilteposition")])
        parts = []
        for element in structural:
            if element.localName in ordinary:
                parts.append(element.getAttribute("nr"))
            parts[-1] += element.getAttribute("ftnr") + element.getAttribute("mfv")
        codes[".".join(parts)] = None
    assert list(codes) == expected["onorm"][key], filename
print("Independent XML DOM verified exact GAEB, X31 and ONLV source references.")
