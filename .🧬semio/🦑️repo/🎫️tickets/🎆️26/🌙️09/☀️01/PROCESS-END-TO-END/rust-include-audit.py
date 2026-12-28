import json
import os
import re
import sys
from pathlib import Path

PATTERN = re.compile(r'\binclude(?:_str|_bytes)?!\s*\(\s*(?:"([^"\\\n]+)"|r(#+)"([^"\n]+)"\2)')
EXCLUDED = {"dist", "node_modules", "target"}
missing = []
scanned = 0

for root in map(Path, sys.argv[1:]):
    for base, directories, files in os.walk(root, followlinks=False):
        directories[:] = [name for name in directories if name not in EXCLUDED and not name.startswith(".")]
        for name in files:
            if not name.endswith(".rs"):
                continue
            path = Path(base) / name
            text = path.read_text(encoding="utf-8")
            scanned += 1
            for reference in PATTERN.finditer(text):
                value = reference.group(1) or reference.group(3)
                target = path.parent / value
                if not target.is_file():
                    missing.append({"source": str(path), "line": text.count("\n", 0, reference.start()) + 1,
                                    "target": os.path.normpath(target)})

output = Path(__file__).parent / "🗑️generated"
output.mkdir(exist_ok=True)
(output / "rust-includes.json").write_text(json.dumps({"scanned": scanned, "missing": missing}, ensure_ascii=False, indent=2) + "\n")
print(f"{scanned} Rust files, {len(missing)} absent literal include targets")
