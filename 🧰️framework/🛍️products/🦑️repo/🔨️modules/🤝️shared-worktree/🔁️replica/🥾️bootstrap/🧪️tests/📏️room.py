"""🔮️ Independent oracle of the pack estimate (standard library): reads the same `git count-objects -v` reports line by line."""
import json
import pathlib
import sys

fixture = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "📏️count-objects.json").read_text(encoding="utf-8"))


def estimate(text):
    fields = dict(line.split(": ", 1) for line in text.splitlines() if ": " in line)
    if "size" not in fields or "size-pack" not in fields:
        return None
    return (int(fields["size"]) + int(fields["size-pack"])) * 1024


failures = [case["name"] for case in fixture["cases"] if estimate(case["text"]) != case["bytes"]]
print(f"{len(fixture['cases'])} cases, {len(failures)} failed")
for failure in failures:
    print(failure)
sys.exit(1 if failures else 0)
