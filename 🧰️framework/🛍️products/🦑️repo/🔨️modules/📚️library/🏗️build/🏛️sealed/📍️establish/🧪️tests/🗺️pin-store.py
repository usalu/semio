import json, pathlib, sys

def store(case):
    named = case["variable"]
    return named if named and named.startswith("/") else case["fallback"]

cases = json.loads((pathlib.Path(__file__).parent / "🗺️pin-store.json").read_text())["cases"]
bad = [case["name"] for case in cases if store(case) != case["expected"]]
if bad:
    print("disagree:", bad)
    sys.exit(1)
print(f"{len(cases)} cases agree")
