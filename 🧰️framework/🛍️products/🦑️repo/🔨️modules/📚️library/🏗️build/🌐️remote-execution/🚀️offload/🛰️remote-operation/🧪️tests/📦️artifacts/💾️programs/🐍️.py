"""💾️ Independent oracle of `cargoProgramArtifactsV1`: prints, for every case, the programs the JSON report names for the requested packages (standard library only, own package id parsing)."""
import json
import os
import sys

rows = []
for case in json.load(open(sys.argv[1], encoding="utf-8"))["cases"]:
    paths = {}
    for text in case["lines"]:
        try:
            entry = json.loads(text)
        except ValueError:
            continue
        if not isinstance(entry, dict) or entry.get("reason") != "compiler-artifact":
            continue
        folder, fragment = entry["package_id"].rsplit("#", 1)
        name = fragment.split("@")[0] if "@" in fragment else os.path.basename(folder)
        program = entry["executable"]
        if name in case["packages"] and program and "bin" in entry["target"]["kind"] and not entry["profile"]["test"]:
            paths["native/" + case["configuration"] + "/" + os.path.basename(program)] = program
    rows.append([{"source": paths[path], "path": path} for path in sorted(paths)])
print(json.dumps(rows))
