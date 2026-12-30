"""🔮️ Independent oracle of the hold vectors (standard library): only a complete document of version 1 with `held` false releases."""
import json
import re
import sys


def stated(text):
    try:
        found = json.loads(text)
    except (TypeError, ValueError):
        return None
    if not isinstance(found, dict) or type(found.get("version")) is not int or found["version"] != 1 or not isinstance(found.get("held"), bool):
        return None
    reason = found.get("reason")
    words = isinstance(reason, dict) and all(isinstance(reason.get(name), str) and reason[name] for name in ("en", "de"))
    return found if words and isinstance(found.get("since"), str) and re.fullmatch(r"\d{4}-\d{2}-\d{2}", found["since"]) else None


cases = json.load(open(sys.argv[1], encoding="utf-8"))["cases"]
wrong = [row["id"] for row in cases if (stated(row["text"]) is not None, stated(row["text"]) is None or stated(row["text"])["held"]) != (row["stated"], row["held"])]
json.dump({"cases": len(cases), "failures": wrong}, sys.stdout)
