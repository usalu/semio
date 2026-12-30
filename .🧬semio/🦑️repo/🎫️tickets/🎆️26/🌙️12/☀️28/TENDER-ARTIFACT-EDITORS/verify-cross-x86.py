"""🔎 Verify cross-runtime GAEB X86 amounts with ElementTree and Decimal."""
from decimal import Decimal
import json
from pathlib import Path
import xml.etree.ElementTree as ET

fixture = Path(__file__).parent / "🗑️generated" / "cross-order"
expected = json.loads((fixture / "expected.json").read_text(encoding="utf-8"))
ns = {"": "http://www.gaeb.de/GAEB_DA_XML/DA86/3.4"}

for engine in ("browser", "native"):
    variants = ("single", "mixed", "foreign") if engine == "browser" else ("single", "mixed", "foreign", "revised")
    for variant in variants:
        root = ET.parse(fixture / f"{engine}-{variant}.x86").getroot()
        award = root.find("Award", ns)
        bill = award.find("BoQ", ns)
        assert award.findtext("DP", namespaces=ns) == "86"
        assert root.findtext("GAEBInfo/Date", namespaces=ns) == expected["fileDate"]
        assert bill.findtext("BoQInfo/Date", namespaces=ns) == expected["single"]["date"]
        assert award.findtext("AwardInfo/ContrDate", namespaces=ns) == expected["order"]["date"] + ("+02:00" if variant == "foreign" else "")
        assert bill.findtext("BoQInfo/Name", namespaces=ns) == expected["single"]["number"]
        assert award.findtext("AwardInfo/ContrNo", namespaces=ns) == expected["order"]["number"]
        for role, wire in (("owner", "OWN"), ("contractor", "CTR")):
            address = award.find(wire + "/Address", ns)
            for key, tag in (("name", "Name1"), ("street", "Street"), ("postalCode", "PCode"), ("city", "City")):
                assert address.findtext(tag, namespaces=ns) == expected["order"][role][key]

        items = bill.findall(".//Item", ns)
        extract = lambda element, tag: Decimal(element.findtext(tag, namespaces=ns))
        assert [extract(item, "Qty") for item in items] == [Decimal("1.5"), Decimal("2")]
        assert [extract(item, "UP") for item in items] == [Decimal("9.91" if variant == "revised" else "2.67"), Decimal("10")]
        first = Decimal("14.87" if variant == "revised" else "4.01")
        assert [extract(item, "IT") for item in items] == [first, Decimal("20")]
        info = bill.find("BoQInfo/Totals", ns)
        category = bill.find("BoQBody/BoQCtgy/Totals", ns)
        for group in (info, category):
            assert extract(group, "Total") == first + Decimal("20")
            if variant in ("mixed", "revised"):
                amounts = {Decimal(part.get("VATPcnt")): (extract(part, "TotalNetPart"), extract(part, "VATAmount"))
                           for part in group.findall("VATPart", ns)}
                assert amounts == {
                    Decimal("2.6"): (Decimal("20"), Decimal("0.52")),
                    Decimal("8.1"): (first, Decimal("1.20" if variant == "revised" else "0.32")),
                }
                assert extract(group, "TotalGross") == Decimal("36.59" if variant == "revised" else "24.85")
        if variant in ("single", "foreign"):
            assert extract(info, "VAT") == Decimal("8.1")
            assert extract(info, "TotalGross") == Decimal("25.95")
        if variant == "foreign":
            assert award.findtext("AwardInfo/AcceptType", namespaces=ns) == "Abnahme vor Ort"

print("ElementTree verified GAEB order fields, separate dates, prices and tax allocations")
