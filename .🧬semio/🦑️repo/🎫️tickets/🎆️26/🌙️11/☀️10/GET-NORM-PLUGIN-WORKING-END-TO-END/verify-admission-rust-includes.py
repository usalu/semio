from pathlib import Path
import re
import sys

root = Path(sys.argv[1])
pattern = re.compile(r'#\[path\s*=\s*"([^"]+)"|include_(?:str|bytes)!\("([^"]+)"\)')
missing = []
for source in root.rglob("*.rs"):
    for match in pattern.finditer(source.read_text()):
        relative = match[1] or match[2]
        if not (source.parent / relative).is_file():
            missing.append(f"{source}: {relative}")
for failure in missing:
    print(failure)
if missing:
    sys.exit(1)
print("All admission Rust path and fixture references resolve")
