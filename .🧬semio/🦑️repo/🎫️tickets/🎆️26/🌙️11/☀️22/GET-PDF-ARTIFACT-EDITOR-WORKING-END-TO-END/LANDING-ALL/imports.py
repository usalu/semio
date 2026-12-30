#!/usr/bin/env python3
"""🧷️ Collisions `patch` cannot see in TypeScript: relative imports that stopped resolving, and names imported from a module that no longer exports them."""
import json, os, re, sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import discover

WORK = discover.WORK
CLAUSE = re.compile(r"""(?m)^\s*(?:import|export)\s+(?:type\s+)?\{([^}]*)\}\s*from\s*["']([^"']+)["']""")
RELATIVE = re.compile(r"""(?m)^\s*(?:import|export)\b[^;'"]*?\bfrom\s*["'](\.[^"']+)["']|import\(\s*["'](\.[^"']+)["']\s*\)|^\s*import\s+["'](\.[^"']+)["']""")


def scan(side):
    root = WORK / side
    files = {path: Path(path).read_text(encoding="utf-8", errors="replace") for path in discover.walk(root)}
    known = discover.packages(root)

    def resolve(path, specifier):
        specifier = specifier.split("?")[0]
        starts = [os.path.join(os.path.dirname(path), specifier)] if specifier.startswith(".") else discover.bare(specifier, known)
        return next((c for start in starts for c in discover.candidates(start) if os.path.isfile(c)), None)

    def exports(module, name, seen):
        if module in seen:
            return False
        seen.add(module)
        text = files.get(module)
        if text is None:
            return True
        escaped = re.escape(name)
        if re.search(rf"\bexport\s+(?:declare\s+)?(?:async\s+)?(?:abstract\s+)?(?:function\*?|const|let|var|class|type|interface|enum|namespace)\s+{escaped}(?![\w$])", text):
            return True
        if any(name in [part.split(" as ")[-1].strip().removeprefix("type ").strip() for part in clause.split(",")] for clause in re.findall(r"\bexport\s+(?:type\s+)?\{([^}]*)\}", text)):
            return True
        if re.search(rf"\bexport\s*\*\s*as\s+{escaped}(?![\w$])", text):
            return True
        return any((target := resolve(module, star)) is None or exports(target, name, seen) for star in re.findall(r"""\bexport\s*(?:type\s*)?\*\s*from\s*["']([^"']+)["']""", text))

    missing = set()
    for path, text in files.items():
        relative = os.path.relpath(path, root)
        for match in RELATIVE.finditer(text):
            specifier = next(g for g in match.groups() if g)
            if not resolve(path, specifier):
                missing.add((relative, specifier, "<file>"))
        for clause, specifier in CLAUSE.findall(text):
            target = resolve(path, specifier)
            if not target or target.endswith(".json"):
                continue
            for part in re.sub(r"//[^\n]*|/\*.*?\*/", "", clause, flags=re.S).split(","):
                name = part.strip().removeprefix("type ").split(" as ")[0].strip()
                if name and name != "default" and not exports(target, name, set()):
                    missing.add((relative, specifier, name))
    return missing


base, patched = scan("base"), scan("all")
print(f"unresolved on base {len(base)}, on all {len(patched)}")
for label, entries in (("NEW", patched - base), ("FIXED", base - patched)):
    for entry in sorted(entries):
        print(label, *entry)
