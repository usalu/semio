from decimal import Decimal, ROUND_HALF_UP
import json
from pathlib import Path
import re
import sys
import xml.etree.ElementTree as ET


folder = Path(sys.argv[1])
fixture = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))
source = (folder / "issued-full.x83").read_bytes()
plain = (folder / "issued-plain.x83").read_bytes()
assert re.sub(rb"(\A<\?xml[^>]+>\n)<!--semio-tender-v2:[^-]*-->\n", rb"\1", source) == plain


def name(node):
    return node.tag.rsplit("}", 1)[-1]


def single(node, local):
    return next(child for child in node if name(child) == local)


def positions(node, code=()):
    for child in node:
        kind = name(child)
        if kind == "BoQCtgy":
            yield from positions(child, (*code, child.attrib["RNoPart"]))
        elif kind == "Item":
            suffix = (child.attrib["RNoIndex"],) if "RNoIndex" in child.attrib else ()
            yield ".".join((*code, child.attrib["RNoPart"], *suffix)), child
        else:
            yield from positions(child, code)


request = ET.fromstring(plain)
bid = ET.parse(folder / "received.x84").getroot()
assert single(single(request, "GAEBInfo"), "Date").text == fixture["issueDate"]
assert all(name(node) not in {"UP", "IT"} for node in request.iter())
original = dict(positions(request))
quoted = dict(positions(bid))
assert original.keys() == quoted.keys()
amounts = []
for code, offer in quoted.items():
    price = Decimal(single(offer, "UP").text)
    quantity = Decimal(single(original[code], "Qty").text)
    extended = (price * quantity).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP)
    assert Decimal(single(offer, "IT").text) == extended
    amounts.append(extended)
totals = single(single(single(single(bid, "Award"), "BoQ"), "BoQInfo"), "Totals")
assert Decimal(single(totals, "Total").text) == sum(amounts)
rate = Decimal(str(fixture["vat"]))
assert Decimal(single(totals, "VAT").text) == rate
gross = sum(amounts) + (sum(amounts) * rate / 100).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP)
assert Decimal(single(totals, "TotalGross").text) == gross
print("ElementTree and Decimal verified the archived request, position references and quote amounts.")
