from decimal import Decimal, ROUND_HALF_UP
import json
from pathlib import Path
import sys
import xml.etree.ElementTree as ET


folder = Path(sys.argv[1])
fixture = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"), parse_float=Decimal)


def name(node):
    return node.tag.rsplit("}", 1)[-1]


def check(filename, quantity, explicit):
    xml = filename.read_bytes()
    root = ET.fromstring(xml)
    items = [node for node in root.iter() if name(node) == "Item"]
    current = next(node for node in items if node.attrib.get("RNoPart") == fixture["position"].rsplit(".", 1)[-1])
    catalog = fixture["catalog"]
    fields = {name(part): part.text for part in current}
    assert [name(part) for part in current if name(part) in catalog] == list(catalog)
    assert {field: Decimal(fields[field]) for field in catalog} == catalog
    assert fixture["sourceComment"].encode() in xml
    assert Decimal(fields["Qty"]) == quantity
    unit_price = fixture["newPrice"] if explicit else catalog["UPAvg"]
    if explicit:
        children = [name(part) for part in current]
        assert children.index("UP") < children.index("UPFrom")
        assert Decimal(fields["UP"]) == unit_price
    else:
        assert "UP" not in fields
    extended = (unit_price * quantity).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP)
    assert Decimal(fields["IT"]) == extended
    total = next(Decimal(part.text) for node in root.iter() if name(node) == "Totals" for part in node if name(part) == "Total")
    assert total == sum(Decimal(part.text) for node in items for part in node if name(part) == "IT")


for phase in fixture["phases"]:
    check(folder / f"catalog-quantity.x{phase}", fixture["newQuantity"], False)
    check(folder / f"catalog-explicit.x{phase}", fixture["newQuantity"], True)
check(folder / "catalog-existing-up.x82", Decimal("2.5"), True)
print("ElementTree and Decimal verified catalogue range order and retained values, explicit prices and amended totals.")
