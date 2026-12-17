from pathlib import Path
import json
import re
import sys

cache = Path(".cache/b/r/m/u")
events = {}
with (cache / "x/q369692.jsonl").open(encoding="utf-8") as source:
    for line in source:
        event = json.loads(line)
        if not 1797443899633 <= event.get("atMs", 0) <= 1797460200000:
            continue
        key = event.get("key")
        if not isinstance(key, str) or not re.fullmatch(r"[a-f0-9]{64}", key):
            continue
        events.setdefault(key, {})[event["kind"]] = event

selected = []
objects = {}
for key, history in sorted(events.items(), key=lambda row: -row[1].get("miss", {}).get("milliseconds", 0)):
    miss = history.get("miss", {})
    if not history.get("publish") or miss.get("milliseconds", 0) < 60_000:
        continue
    shard = cache / "e" / key[:2] / key
    rows = (json.loads(candidate.read_text()) for candidate in shard.glob("*.json") if candidate.is_file() and not candidate.is_symlink())
    outputs = {}
    for entry in rows:
        if entry.get("key") != key:
            continue
        outputs.update({item["sha256"]: item["bytes"] for item in entry["outputs"]})
    if not outputs or sum({**objects, **outputs}.values()) > 400_000_000 or len(selected) == 20:
        continue
    objects.update(outputs)
    selected.append({"crate": miss["crate"], "key": key, "durationMs": miss["milliseconds"]})

assert 0 < len(selected) <= 20
assert len(sys.argv) == 2 and sys.argv[1] in ("--count", "--write")
print(json.dumps({"count": len(selected), "outputBytes": sum(objects.values()), "observedMissMs": sum(row["durationMs"] for row in selected)}))
if sys.argv[1] == "--write":
    destination = Path(__file__).parent / "🗑️generated/hub-retry-cache-plan.json"
    with destination.open("x", encoding="utf-8") as sink:
        json.dump({"version": 1, "selected": selected}, sink)
