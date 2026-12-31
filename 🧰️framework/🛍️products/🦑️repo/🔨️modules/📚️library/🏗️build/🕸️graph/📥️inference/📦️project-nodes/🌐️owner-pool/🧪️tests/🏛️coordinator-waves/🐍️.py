"""🏛️ Independent oracle of the coordinator's pool: which published waves it may work on and what it says when it may work on none."""
import json
import pathlib
import re

fixture = json.loads((pathlib.Path(__file__).parent / "🔣️.json").read_text(encoding="utf-8"))


def served(host, publisher):
    return host is None or publisher == re.sub(r"[^A-Za-z0-9._@/+-]", "-", host)


failures = [case["name"] for case in fixture["cases"] if [served(case["host"], publisher) for publisher in case["publishers"]] != case["served"] or (None if any(case["served"]) else "coordinator") != case["reason"]]
print(json.dumps({"cases": len(fixture["cases"]), "failures": failures}, ensure_ascii=False))
raise SystemExit(1 if failures else 0)
