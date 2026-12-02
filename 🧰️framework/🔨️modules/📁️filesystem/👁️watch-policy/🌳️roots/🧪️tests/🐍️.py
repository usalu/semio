#!/usr/bin/env python3
"""🐍️ Independent oracle of the watch roots: it shares no code with `../🟦️.ts` and replays the language-agnostic plan fixture."""
import json, pathlib, unicodedata

here = pathlib.Path(__file__).parent
cases = json.loads((here / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf8"))["plans"]


def plan(entries, layout):
    excluded = {unicodedata.normalize("NFC", name) for name in layout["excluded"]}
    expanded = layout.get("expanded", {})
    shallow, recursive = [""], []
    for entry in sorted(entries, key=lambda item: item["name"]):
        if not entry["directory"] or unicodedata.normalize("NFC", entry["name"]) in excluded:
            continue
        if entry["name"] in expanded:
            shallow.append(entry["name"])
            recursive.extend(entry["name"] + "/" + child for child in expanded[entry["name"]])
        else:
            recursive.append(entry["name"])
    return {"shallow": shallow, "recursive": recursive}


for case in cases:
    got = plan(case["entries"], case["layout"])
    assert got == case["plan"], (case["name"], got)
print(f"ok {len(cases)}")
