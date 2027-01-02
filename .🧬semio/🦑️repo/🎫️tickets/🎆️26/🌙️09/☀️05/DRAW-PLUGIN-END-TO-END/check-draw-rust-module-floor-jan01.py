"""🧭️ Check authored explicit Rust module paths before pinning another Draw run."""
from argparse import ArgumentParser
import os
from pathlib import Path
import re

parser = ArgumentParser(description=__doc__)
parser.add_argument("roots", nargs="+", type=Path)
args = parser.parse_args()
module_path = re.compile(r'^\s*#\s*\[\s*path\s*=\s*"([^"\n]+)"\s*\]', re.MULTILINE)
missing = []
sources = 0
for base in args.roots:
    for folder, dirs, names in os.walk(base):
        dirs[:] = [name for name in dirs if not name.startswith(".") and name not in {"node_modules", "target"}]
        for name in names:
            if not name.endswith(".rs") or any("tests" in part for part in Path(folder).parts):
                continue
            source = Path(folder, name)
            text = source.read_text(encoding="utf-8")
            sources += 1
            for match in module_path.finditer(text):
                path = match[1]
                if not path.endswith(".rs") or re.search(r"#\s*\[\s*cfg\(test\)\s*\]\s*$", text[max(0, match.start()-150):match.start()]):
                    continue
                target = source.parent / path
                if not target.is_file():
                    missing.append((str(source), text.count("\n", 0, match.start()) + 1, path))
for source, line, target in sorted(set(missing)):
    print(f"{source}:{line}: {target}")
print(f"{sources} Rust files checked, {len(missing)} missing explicit module declarations")
raise SystemExit(bool(missing))
