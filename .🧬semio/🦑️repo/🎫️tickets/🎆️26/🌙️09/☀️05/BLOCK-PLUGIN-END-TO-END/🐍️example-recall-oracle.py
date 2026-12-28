from pathlib import Path
from urllib.parse import parse_qsl
import json

fixture = json.loads(Path(__file__).with_name("🧫️example-recall.json").read_text())
for row in fixture["cases"]:
    pairs = parse_qsl(row["search"].removeprefix("?"), keep_blank_values=True)
    value = next((value for key, value in pairs if key == "example"), None) or None
    assert value == row["id"] and bool(value) == row["locked"], row
print("independent urllib oracle:", len(fixture["cases"]), "cases")
