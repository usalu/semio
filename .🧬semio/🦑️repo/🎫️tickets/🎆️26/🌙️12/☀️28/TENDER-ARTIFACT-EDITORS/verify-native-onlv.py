"""🔎 Check phase, quantities and unpriced positions in the native ONLV fixture."""

import json
from pathlib import Path
import subprocess
import sys
import xml.etree.ElementTree as ET


artifact = Path("✏️s/🔌️plugins/📑️tender/🗿️artifacts/onorm")
fixture = json.loads((artifact / "🧪️request.json").read_bytes())
baseline = json.loads((artifact / fixture["baseline"]).read_bytes())
output, schema = map(Path, sys.argv[1:])
root = ET.parse(output).getroot()
namespace = "{http://www.oenorm.at/schema/A2063/2021-03-01}"
assert root.tag == f"{namespace}onlv"
bill = root.find(namespace + fixture["phase"])
assert bill is not None
assert all(not list(bill.iter(namespace + name)) for name in fixture["forbiddenFields"])
expected_quantities = [row["quantity"] for row in baseline["items"] if row["kind"] == "item"]
expected_quantities[0] = fixture["editedQuantity"]
assert [float(element.text) for element in bill.iter(namespace + "lvmenge")] == expected_quantities
assert len(list(bill.iter(namespace + "nichtangeboten"))) == len(expected_quantities)
subprocess.run(["xmllint", "--nonet", "--noout", "--schema", str(schema), str(output)], check=True)
print("Verified edited ONLV phase, quantities and unpriced positions.")
