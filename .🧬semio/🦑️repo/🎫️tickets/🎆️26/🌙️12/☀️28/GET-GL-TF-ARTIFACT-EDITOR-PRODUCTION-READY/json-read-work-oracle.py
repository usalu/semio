import json
from pathlib import Path
p=Path("🧰️framework/🔨️modules/🎒️pack/🔤️json/🧮️parser-and-grammar-cursor/🎟️work/🧪️tests/🧫️read-work.json")
fixture=json.loads(p.read_text())
assert json.loads(fixture["lookahead"])=={}
text='"'+fixture["stringByte"]*fixture["repeat"]+'"'
assert json.loads(text)==fixture["stringByte"]*fixture["repeat"]
assert fixture["workGrant"]<fixture["lookupWork"]
print("Python JSON validated the demand and bounded-work source fixtures")
