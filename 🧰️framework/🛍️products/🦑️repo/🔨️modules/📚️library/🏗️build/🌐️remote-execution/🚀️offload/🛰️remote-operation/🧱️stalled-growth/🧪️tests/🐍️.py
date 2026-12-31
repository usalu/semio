"""🧱️ Independent model: after which line of its output a job that cannot grow is ended, and for which unit."""
import json
from pathlib import Path

found = {}
for case in json.loads((Path(__file__).parent / "🔣️.json").read_text(encoding="utf-8"))["cases"]:
    failed, waits, end = False, {}, None
    for number, line in enumerate(case["lines"], 1):
        failed = failed or "growth worker exited" in line
        words = line.split()
        if words[:2] == ["[admission]", "unit"] and words[3:6] == ["still", "waits", "for"]:
            waits[words[2]] = waits.get(words[2], 0) + 1
            if failed and waits[words[2]] >= 2:
                about = words.index("about")
                end = {"ends": number, "unit": words[2], "predicted": int(words[about + 1]), "grant": int(words[about + 4])}
                break
    found[case["id"]] = end
print(json.dumps(found))
