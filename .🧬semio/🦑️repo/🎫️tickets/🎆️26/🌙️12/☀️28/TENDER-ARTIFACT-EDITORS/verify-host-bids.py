from decimal import Decimal as D, ROUND_HALF_UP
from pathlib import Path
from xml.etree import ElementTree as XML
import json

root = Path(__file__).parent / "🗑️generated" / "profile-output"
fixture = json.loads(Path("🧪️tests/position-vat.json").read_text())
doc = fixture["document"]
expected = [(D(str(row["quantity"])), D(str(row["price"])), D(str(row.get("tax", doc["tax"])))) for row in doc["items"] if row["kind"] == "item"]
rounded = lambda n: n.quantize(D(".01"), rounding=ROUND_HALF_UP)
for ext in ("x84", "onlv"):
    tree = XML.parse(root / ("bid." + ext))
    for node in tree.iter():
        node.tag = node.tag.split("}")[-1]
    gaeb = ext == "x84"
    rates = {p.attrib["ustkennzeichen"]: D(p.findtext("ustsatz")) for p in tree.iter("ustanteil")}
    buckets = {}
    actual = []
    for row in tree.iter("Item" if gaeb else "pos-eigenschaften"):
        if not gaeb and row.find("lvmenge") is None:
            continue
        qty = D(row.findtext("Qty" if gaeb else "lvmenge"))
        price = D(row.findtext("UP" if gaeb else "preis/gesamt"))
        tax = D(row.findtext("VAT")) if gaeb else rates[row.findtext("ustkennzeichen")]
        actual.append((qty, price, tax))
        line = rounded(qty * price)
        assert line == D(row.findtext("IT" if gaeb else "pospreis"))
        buckets[tax] = buckets.get(tax, D(0)) + line
    assert actual == expected
    parts = {r: (net, rounded(net * r / 100)) for r, net in buckets.items()}
    gross = sum(n + t for n, t in parts.values())
    assert gross * 100 == fixture["grossCents"]
    if gaeb:
        stated = {D(p.attrib["VATPcnt"]): (D(p.findtext("TotalNetPart")), D(p.findtext("VATAmount"))) for p in tree.findall(".//BoQ/BoQInfo/Totals/VATPart")}
        total = tree.findtext(".//BoQ/BoQInfo/Totals/TotalGross")
    else:
        stated = {D(p.findtext("ustsatz")): (D(p.findtext("netto")), D(p.findtext("ustbetrag"))) for p in tree.iter("ustanteil")}
        total = tree.findtext(".//angebotspreis")
    assert parts == stated, (ext, parts, stated)
    assert gross == D(total)
    print(ext, len(actual), len(parts), gross)
