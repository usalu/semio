"""🧮 Predict whether a released grant covers a request with signed headroom."""
import json
from pathlib import Path

cases = json.loads((Path(__file__).parent / ".." / "🧫️fixtures" / "🔣️signed-headroom.json").read_text(encoding="utf-8"))
result = [case["needMegabytes"] <= sum((case["spareMegabytes"], case["releasedMegabytes"])) for case in cases]
assert result == [case["fits"] for case in cases]
print(json.dumps(result))
