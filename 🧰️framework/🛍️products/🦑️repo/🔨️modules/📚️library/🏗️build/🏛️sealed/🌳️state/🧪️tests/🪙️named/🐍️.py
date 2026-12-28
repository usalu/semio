"""🪙️ Second implementation of the names a manifest holds: the whole text matched at once."""
import json, pathlib, re, sys

cases = json.loads((pathlib.Path(sys.argv[1]) / "named.json").read_text(encoding="utf-8"))["cases"]
print(json.dumps([sorted(set(re.findall(r'"(?:sha256|proven)":"([0-9a-f]{64})"', case["text"]))) for case in cases]))
