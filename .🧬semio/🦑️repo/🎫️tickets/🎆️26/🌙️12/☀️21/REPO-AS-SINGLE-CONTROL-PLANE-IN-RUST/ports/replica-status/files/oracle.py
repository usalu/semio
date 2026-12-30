"""🐍️ Independent judgement of the shared status-summary cases."""
import json
import pathlib
import sys

fixture = json.loads((pathlib.Path(__file__).parent / "🔣️.json").read_text(encoding="utf-8"))


def judge(text, daemon):
    if text is None:
        return "none", None
    try:
        summary = json.loads(text)
        counts = [summary[key] for key in ("wallMs", "files", "incoming", "incomingBytes")]
        if summary["version"] != 1 or not all(isinstance(value, int) and value >= 0 for value in counts):
            return "broken", None
    except (ValueError, KeyError, TypeError):
        return "broken", None
    age = max(fixture["now"] - summary["wallMs"], 0)
    source = "summary" if not daemon else "daemon" if age <= fixture["freshMilliseconds"] else "daemon-stale"
    return source, age // 1000


def gathered(text, source):
    at = None if source in ("none", "broken") else json.loads(text).get("storeWallMs")
    age = None if at is None else max(fixture["now"] - at, 0)
    return None if age is None else age // 1000, age is not None and age > 2 * fixture["freshMilliseconds"]


wrong = [case["id"] for case in fixture["cases"] if judge(case["text"], case["daemon"]) != (case["source"], case["ageSeconds"]) or gathered(case["text"], case["source"]) != (case["storeAgeSeconds"], case["storeStale"])]
print(json.dumps({"cases": len(fixture["cases"]), "wrong": wrong}))
sys.exit(1 if wrong else 0)
