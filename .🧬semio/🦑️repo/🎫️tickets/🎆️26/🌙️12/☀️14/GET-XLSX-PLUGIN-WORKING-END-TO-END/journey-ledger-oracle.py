"""📋 Independently evaluate the neutral locale/case coverage outcomes."""
import json
from collections import Counter
from pathlib import Path
fixture = json.loads((Path(__file__).parent / "journey-ledger-cases.json").read_text())
plan = [(locale, case, "pass") for locale in fixture["locales"] for case in fixture["cases"]]
def check(entries):
    return all(status == "pass" for _, _, status in entries) and Counter((locale, case) for locale, case, _ in entries) == Counter((locale, case) for locale, case, _ in plan)
cases = {"complete": plan, "missing": plan[:-1], "duplicate": plan + [plan[0]], "provisional": [(plan[0][0], plan[0][1], "provisional"), *plan[1:]], "extra": [*plan, ("fr", "fixture", "pass")], "failure": [*plan, ("de", "receipt", "fail")]}
assert {name: check(entries) for name, entries in cases.items()} == fixture["outcomes"]
print("independent locale/case coverage oracle: pass")
