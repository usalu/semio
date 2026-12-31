"""🔮️ Independent oracle of the compile gate in the release path (standard library): the same cases decided by its own rules."""
import json
import pathlib
import sys

fixture = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf-8"))


def decide(missing, verdict):
    if missing:
        return {"leaves": False, "how": None, "held": "missing", "asked": False}
    leaves = verdict in ("passed", "unchecked")
    return {"leaves": leaves, "how": verdict if leaves else None, "held": "compile" if verdict == "red" else None, "asked": True}


failures = [case["name"] for case in fixture["cases"] if decide(case["missing"], case["verdict"]) != {key: case[key] for key in ("leaves", "how", "held", "asked")}]
print(f"{len(fixture['cases'])} cases, {len(failures)} failed")
for failure in failures:
    print(failure)
sys.exit(1 if failures else 0)

