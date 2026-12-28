import json
from pathlib import Path
p=Path("🧰️framework/🔨️modules/🎒️pack/🔤️json/🧮️parser-and-grammar-cursor/🎟️work/👁️lookahead/🧪️tests/cases.json")
fixture=json.loads(p.read_text())
for row in fixture["cases"]:
    data=row["input"].encode(); offset=row["offset"]
    value=data[offset] if offset<len(data) else None
    assert value==row["value"] and (value in (ord("{"),ord("[")))==row["container"]
    if data: json.loads(data)
assert fixture["lookupWork"]>0
print("Python JSON verified lookahead values, EOF and container classification")
