"""🔎 Check the native receiving octet fixture with fontTools' independent byte codec."""
import json
from pathlib import Path
from fontTools.misc.textTools import hexStr, readHex

root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🔨️modules/🌱️value/📦️paged/🛬️receive/🎟️work/🧪️tests/🔣️octets.json"
case = json.loads(fixture.read_text())
assert hexStr(bytes(case["input"])) == case["hex"]
assert list(readHex(case["hex"])) == case["input"]
print(f"fontTools verified {len(case['input'])} octets")
