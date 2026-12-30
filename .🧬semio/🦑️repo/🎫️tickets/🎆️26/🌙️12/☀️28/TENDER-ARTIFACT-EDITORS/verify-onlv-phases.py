from decimal import Decimal, ROUND_HALF_UP
import json
from pathlib import Path
import subprocess
import xml.etree.ElementTree as ET

ticket = Path(__file__).parent
generated = ticket / "🗑️generated/onlv"
fixtures = Path("✏️s/🔌️plugins/📑️tender/formats/tests")
data = json.loads((fixtures / "onorm-phases.json").read_text())
ns = {"o": "http://www.oenorm.at/schema/A2063/2021-03-01"}
cents = Decimal("0.01")

def check(file, doc, priced):
    root = ET.parse(file).getroot()
    profile = "angebots-lv" if priced else "ausschreibungs-lv"
    bill = root.find(f"o:{profile}", ns)
    assert bill is not None, file
    prices = []
    items = [row for row in doc["items"] if row["kind"] == "item"]
    positions = [pos for pos in bill.findall(".//o:pos-eigenschaften", ns) if pos.find("o:einheit", ns) is not None]
    assert len(positions) == len(items), file
    for pos, row in zip(positions, items):
        assert Decimal(pos.findtext("o:lvmenge", namespaces=ns)) == Decimal(str(row["quantity"])), file
        if priced:
            unit_price = Decimal(pos.findtext("o:preis/o:gesamt", namespaces=ns))
            total = (unit_price * Decimal(str(row["quantity"]))).quantize(cents, rounding=ROUND_HALF_UP)
            assert unit_price == Decimal(str(row["price"])), file
            assert Decimal(pos.findtext("o:pospreis", namespaces=ns)) == total, file
            prices.append(total)
        else:
            assert pos.find("o:nichtangeboten", ns) is not None, file
    if priced:
        company = bill.findtext("o:kenndaten/o:bieter_auftragnehmer/o:firma/o:name", namespaces=ns)
        assert company == data["bidder"]["name"], file
        assert root.findtext("o:metadaten/o:erstelltam", namespaces=ns) == data["date"] + "T00:00:00Z", file
        summary = bill.find("o:summenormalausfuehrung", ns)
        net = sum(prices)
        vat = (net * Decimal(str(doc["tax"])) / 100).quantize(cents, rounding=ROUND_HALF_UP)
        assert Decimal(summary.findtext("o:summe-des-lv", namespaces=ns)) == net, file
        assert Decimal(summary.findtext("o:ust/o:ustbetrag", namespaces=ns)) == vat, file
        assert Decimal(summary.findtext("o:angebotspreis", namespaces=ns)) == net + vat, file
    else:
        for name in ("preis", "pospreis", "ust", "summenormalausfuehrung", "lv-summe"):
            assert bill.find(f".//o:{name}", ns) is None, (file, name)

schema = generated / "schema_a2063_2021-03-15/onlv.xsd"
files = []
for name in data["sources"]:
    tender = json.loads((fixtures / name).read_text())
    for bare in ("", "-bare"):
        for prefix in ("invitation", "bid"):
            file = generated / f"{prefix}-{Path(name).stem}{bare}.onlv"
            check(file, tender, priced=prefix == "bid")
            files.append(file)
name_only = generated / "bid-name-only.onlv"
check(name_only, json.loads((fixtures / data["sources"][0]).read_text()), priced=True)
files.append(name_only)
subprocess.run(["xmllint", "--nonet", "--noout", "--schema", schema, *files], check=True)
print(f"Verified Austrian Standards XSD, phase metadata and Decimal calculations in {len(files)} documents.")
