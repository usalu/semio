"""🥧️ Independent model of the room for kept inputs: a tenth of the disk that would be free without them, at least two GiB; -1 stands for unbounded."""
import json
from pathlib import Path

here = Path(__file__).parent
rules = json.loads((here.parent / "🧬️schema/🔣️.json").read_text(encoding="utf-8"))["policy"]
found = {}
for case in json.loads((here / "🔣️.json").read_text(encoding="utf-8"))["cases"]:
    known = sorted(value for value in case["freeBytes"] if value is not None)
    found[case["id"]] = max(rules["minimumBytes"], (known[0] + case["cacheBytes"]) * rules["shareBasisPoints"] // 10000) if known else -1
print(json.dumps(found))

