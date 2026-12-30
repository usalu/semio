"""🔍 Check explicit Rust module paths and literal includes on one WFC source cut."""
import re
import subprocess
from pathlib import Path

roots = ("🧰️framework", "✏️s/🔌️plugins/🀄️wfc", "🌎️hub/🧩️compositions/🀄️wfc")
patterns = (
    (r'(?m)^#\s*\[path\s*=\s*"([^"]+)"\]\s*\n(?:#\s*\[[^\n]+\]\s*\n)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;', r'^#\s*\[path\s*=', "explicit module"),
    (r'\binclude_(?:str|bytes)!\(\s*"([^"]+)"\s*\)', r'include_(str|bytes)!', "literal include"),
)
missing_any = False
for pattern, query, label in patterns:
    result = subprocess.run(["rg", "-l", query, "-g", "*.rs", *roots], capture_output=True, text=True)
    if result.returncode not in (0, 1):
        raise SystemExit(result.stderr or result.returncode)
    checked = 0
    missing = []
    for name in result.stdout.splitlines():
        file = Path(name)
        if any("🧪" in section or "🧫" in section for section in file.parts):
            continue
        text = file.read_text()
        for match in re.finditer(pattern, text):
            checked += 1
            if not (file.parent / match[1]).is_file():
                missing.append((file, text.count("\n", 0, match.start()) + 1, match[1]))
    missing_any |= bool(missing)
    print(f"{label}: {checked} checked, {len(missing)} absent")
    for file, line, target in missing:
        print(f"{file}:{line} {target}")

raise SystemExit(int(missing_any))
