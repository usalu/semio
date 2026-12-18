import json
import os
import re
import sys

IMPORT = re.compile(r"""(?:\bfrom\s*|\bimport\s*\(\s*|\bimport\s+)["'](\.{1,2}/[^"']+)["']""")
doc = json.load(open(sys.argv[1], encoding="utf-8"))
base = sys.argv[2]
out = {}
for case in doc["cases"]:
    root = os.path.join(base, case["id"].replace(" ", "-"))
    for path, text in case["files"].items():
        full = os.path.join(root, path)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w", encoding="utf-8") as handle:
            handle.write(text)
    rows = []
    for path in sorted(case["files"]):
        seen = []
        for spec in IMPORT.findall(case["files"][path]):
            target = os.path.normpath(os.path.join(root, os.path.dirname(path), spec))
            if not os.path.exists(target) and spec not in seen:
                seen.append(spec)
        rows += [{"path": path, "import": spec} for spec in seen]
    out[case["id"]] = rows
print(json.dumps(out, ensure_ascii=False))
