"""Checks that every #[path], include! and include_str!/include_bytes! target of the staged files exists in new/ or ~/.rb/rm."""
import os, pathlib, re, sys
home = pathlib.Path.home(); rm = home / ".rb/rm"; new = home / ".rb/work" / sys.argv[1] / "new"
pattern = re.compile(r'(?:#\[path\s*=\s*|\b(include|include_str|include_bytes)!\s*\(\s*)"([^"]+)"')
inline = re.compile(r'^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*\{', re.M)
missing, seen = [], 0
for file in sorted(new.rglob("*.rs")):
    rel = file.relative_to(new); text = file.read_text()
    for match in pattern.finditer(text):
        seen += 1
        macro, target = match.group(1), match.group(2)
        bases = [rel.parent]
        if not macro:
            before = text[:match.start()]
            open_mods = [m for m in inline.finditer(before) if before[m.end():].count("{") - before[m.end():].count("}") >= 0]
            if open_mods:
                nested = rel.parent.joinpath(*[m.group(1) for m in open_mods])
                bases = [nested, rel.parent]
        found = any((root / os.path.normpath(base / target)).is_file() for base in bases for root in (new, rm))
        if not found:
            missing.append(f"{rel}: {target}")
print(f"{seen} targets in staged sources, {len(missing)} missing")
print("\n".join(missing))
sys.exit(1 if missing else 0)
