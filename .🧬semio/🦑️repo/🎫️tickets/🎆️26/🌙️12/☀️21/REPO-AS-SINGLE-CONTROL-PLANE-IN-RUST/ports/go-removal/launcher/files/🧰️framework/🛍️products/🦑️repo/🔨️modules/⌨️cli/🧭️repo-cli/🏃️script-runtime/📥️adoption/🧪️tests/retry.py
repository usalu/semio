"""🐍️ Independent oracle of the rename retry schedule: doubling waits from 10 ms up to 1280 ms."""
import json
import pathlib
import sys

MODULES = pathlib.Path(__file__).resolve().parents[5]
ROWS = json.loads((MODULES / "🚀️launcher/🧪️tests/🧫️fixtures/📥️provision-contract/🔣️.json").read_text(encoding="utf-8"))["renameRetries"]
SCHEDULE = [10 << step for step in range(8)]


def retry(outcomes):
    """⏳️ Calls, waits, total wait and result of one row."""
    for call in range(1, len(SCHEDULE) + 2):
        outcome = outcomes[call - 1] if call <= len(outcomes) else "busy"
        if outcome != "busy" or call > len(SCHEDULE):
            waits = SCHEDULE[: call - 1]
            return [call, waits, sum(waits), "landed" if outcome == "ok" else outcome]


failed = [row["id"] for row in ROWS if retry(row["outcomes"]) != [row["calls"], row["waitsMs"], row["totalMs"], row["result"]]]
print(json.dumps(failed))
sys.exit(1 if failed else 0)
