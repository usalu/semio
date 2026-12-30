import json
from pathlib import Path
fixture=json.loads((Path(__file__).parent / "🧫️remote-cargo-proof.json").read_text())
for case in fixture["cases"]:
    checks=case["checks"]
    actual="accept" if not checks["cancelled"] and all(value for name,value in checks.items() if name!="cancelled") else "refuse"
    assert actual==case["expected"],case["name"]
assert sum(case["expected"]=="accept" for case in fixture["cases"])==1
print(f"Independent model checked {len(fixture["cases"])} admission scenarios")
