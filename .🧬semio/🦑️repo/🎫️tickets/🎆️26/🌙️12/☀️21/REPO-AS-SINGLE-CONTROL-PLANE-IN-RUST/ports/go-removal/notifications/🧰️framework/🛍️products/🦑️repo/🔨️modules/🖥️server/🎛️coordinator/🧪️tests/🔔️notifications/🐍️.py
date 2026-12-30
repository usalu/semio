"""🔔️ Independent oracle of the contributor tracking cases and of the refusal texts."""
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
CASES = json.loads((HERE.parent / "🧫️fixtures" / "🔔️notifications.json").read_text(encoding="utf-8"))["work"]
TEXTS = json.loads((HERE.parents[1] / "🔔️notifications" / "📖️texts" / "🔣️.json").read_text(encoding="utf-8"))
TRACKED = re.compile(r"(ticket|goal)\.(open|close|reopen|change)\.ended|(contributor)\.(add|remove)\.ended|(todo)\.(create|change|delete)\.ended")


def work(kind, payload):
    matched = TRACKED.fullmatch(kind)
    if not matched or not payload.get("author"):
        return None
    family = matched[1] or matched[3] or matched[5]
    identity = payload.get("github" if family == "contributor" else "id", "")
    if family == "ticket" and not identity and any(payload.get(part) for part in ("year", "month", "day")):
        identity = "%d/%02d/%02d/%s" % (payload.get("year", 0), payload.get("month", 0), payload.get("day", 0), payload.get("slug", ""))
    return [payload["author"], family, identity] if identity else None


found = [f"{case['kind']}: {work(case['kind'], case['payload'])}" for case in CASES if work(case["kind"], case["payload"]) != case["work"]]
found += [f"{code}: needs en and de" for code, text in TEXTS.items() if sorted(text) != ["de", "en"] or not all(text.values())]
print("\n".join(found) or f"{len(CASES)} events and {len(TEXTS)} refusals agree")
sys.exit(1 if found else 0)
