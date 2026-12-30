"""📂 Find absent explicit Rust path declarations before the first-error source evaluator."""
from argparse import ArgumentParser
import json
from pathlib import Path
import re
import os

parser = ArgumentParser()
parser.add_argument("output", type=Path)
parser.add_argument("roots", nargs="+", type=Path)
args = parser.parse_args()
assert all(root.is_dir() for root in args.roots)
excluded = {"node_modules", "dist", "target", "generated", "🤖️generated", "🗑️generated"}
pattern = re.compile(r'#\s*\[\s*path\s*=\s*"([^"]+)"\s*\]\s*(?:pub(?:\s*\([^)]*\))?\s+)?mod\s+(\w+)\s*;')
witnesses = []
files = 0
for root in args.roots:
    for folder, directories, names in os.walk(root):
        directories[:] = [name for name in directories if name not in excluded and not name.startswith(".")]
        for name in names:
            if not name.endswith(".rs"):
                continue
            parent = Path(folder)
            file = parent / name
            text = file.read_text(encoding="utf-8")
            files += 1
            for match in pattern.finditer(text):
                source = parent / match[1]
                if not source.is_file():
                    witnesses.append({
                        "owner": str(file),
                        "line": text.count("\n", 0, match.start()) + 1,
                        "module": match[2],
                        "source": str(source),
                    })
args.output.write_text(json.dumps({"files": files, "witnesses": witnesses}, ensure_ascii=False, indent=2))
print(json.dumps({"files": files, "witnesses": len(witnesses)}))
