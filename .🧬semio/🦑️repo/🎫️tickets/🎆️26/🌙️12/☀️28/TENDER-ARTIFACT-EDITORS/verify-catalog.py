from decimal import Decimal as D, ROUND_HALF_UP
from pathlib import Path
import json
import subprocess
import xml.etree.ElementTree as ET

folder = Path(__file__).parent / "🗑️generated" / "phases"
cases = json.loads(Path("🧪️tests/catalog.json").read_text())
for phase in ("80", "81", "82"):
    xml = folder / ("scenario.x" + phase)
    schema = next((folder / "gaeb").glob("GAEB_DA_XML_" + phase + "_*.xsd"))
    subprocess.run(["xmllint", "--schema", str(schema), "--noout", str(xml)], check=True)
    entries = ET.parse(xml).findall(".//{*}Item")
    assert len(entries) == 2
    for case in cases["expected"]:
        key = {"low":"UPFrom", "mean":"UPAvg", "high":"UPTo"}[case["mode"]]
        prices = [D(node.findtext("{*}UP") or node.findtext("{*}" + key) or node.findtext("{*}UPAvg") or "0") for node in entries]
        amounts = [(D(node.findtext("{*}Qty")) * price).quantize(D("0.01"), rounding=ROUND_HALF_UP) for node, price in zip(entries, prices)]
        assert prices == list(map(lambda x: D(str(x)),case["prices"]))
        assert sum(amounts) == D(str(case["net"]))
        print(phase, case["mode"], sum(amounts))
