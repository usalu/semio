from pathlib import Path
import os, re, sys

STATIC = re.compile(r'''(?:^|\n)[ \t]*(?:import|export)\b[^;]*?\bfrom\s*["'](\.[^"']+)["']|(?:^|\n)[ \t]*import\s*["'](\.[^"']+)["']''')
for raw in sys.argv[1:]:
    root = Path(raw)
    observed = 0
    missing = []
    for directory, children, names in os.walk(root):
        children[:] = [item for item in children if item not in ("node_modules", ".git", "dist", "target") and not Path(directory, item).is_symlink()]
        for name in names:
            source = Path(directory, name)
            if source.suffix not in (".ts", ".tsx", ".mts"):
                continue
            observed += 1
            text = source.read_text(encoding="utf-8")
            for match in STATIC.finditer(text):
                specifier = next(value for value in match.groups() if value is not None)
                target = source.parent / specifier
                if Path(specifier).suffix in (".ts", ".tsx", ".mts", ".json", ".css") and not target.is_file():
                    missing.append((str(source), specifier, os.path.normpath(target)))
    print(f"{root}: {observed} sources, {len(missing)} missing static relative source imports")
    for item in sorted(set(missing)):
        print(*item, sep=" | ")
