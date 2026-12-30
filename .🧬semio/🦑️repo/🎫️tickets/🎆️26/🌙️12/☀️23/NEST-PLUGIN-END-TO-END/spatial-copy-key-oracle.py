import json
from pathlib import Path
fixture = json.loads(Path(__file__).with_name("spatial-copy-key-vectors.json").read_text())
def parse(value):
    if not value.startswith("copy:"): return None
    try: identity, number = value[5:].rsplit("#", 1)
    except ValueError: return None
    if not identity or not number.isascii() or not number.isdigit() or (len(number) > 1 and number[0] == "0"): return None
    index = int(number)
    return (identity, index) if index <= 4294967295 else None
for case in fixture["cases"]:
    assert parse(case["key"]) == (case["partId"], case["copy"])
    assert parse(case["targetKey"]) is None and case["key"] != case["targetKey"]
for value in fixture["invalid"]: assert parse(value) is None
print("interactive copy identity vectors passed")
