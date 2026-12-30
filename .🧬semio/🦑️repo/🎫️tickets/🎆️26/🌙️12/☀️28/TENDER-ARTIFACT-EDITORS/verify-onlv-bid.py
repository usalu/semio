"""Cross-check issued ÖNORM bid amounts using Python Decimal and ElementTree."""
from decimal import Decimal, ROUND_HALF_UP
from pathlib import Path
import subprocess
import sys
import xml.etree.ElementTree as ET

SCHEMA = Path(sys.argv[1])
NS = {"on": "http://www.oenorm.at/schema/A2063/2021-03-01"}
CENT = Decimal("0.01")

def money(amount):
    return amount.quantize(CENT, rounding=ROUND_HALF_UP)

def read(node, field):
    return Decimal(node.findtext("on:" + field, namespaces=NS))

for filename in sys.argv[2:]:
    subprocess.run(["xmllint", "--noout", "--schema", str(SCHEMA), filename], check=True)
    root = ET.parse(filename).getroot()
    bill = root.find("on:angebots-lv", NS)
    assert bill is not None
    net = Decimal(0)
    count = 0
    for item in bill.findall(".//on:pos-eigenschaften[on:preis]", NS):
        quantity = read(item, "lvmenge")
        price = read(item.find("on:preis", NS), "gesamt")
        line = read(item, "pospreis")
        assert money(quantity * price) == line
        net += line
        count += 1
    summary = bill.find("on:summenormalausfuehrung", NS)
    vat = summary.find("on:ust", NS)
    assert net == read(summary, "summe-des-lv") == read(summary, "gesamtpreis")
    tax = money(net * read(vat, "ustsatz") / 100)
    assert tax == read(vat, "ustbetrag")
    assert net + tax == read(summary, "angebotspreis")
    print(f"{Path(filename).name}: {count} positions, net {net}, tax {tax}")
