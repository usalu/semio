from pathlib import Path
import re
from collections import deque

root = Path.cwd()
areas = [
    root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller",
    root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution",
    root / "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🪝️host-ports",
    root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪝️host-ports",
    root / "🧰️framework/🔨️modules/🖱️ui/🧱️elements/⌨️Command",
    root / "🧰️framework/🔨️modules/🖱️ui/🧱️elements/📐️Layout",
]
extensions = (".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".json")
pattern = re.compile(r"(?:\bfrom\s*|\bimport\s*\(\s*|\bimport\s*|\brequire\s*\(\s*)[\"\'](\.{1,2}/[^\"\']+)[\"\']")
queue = deque(f for area in areas if area.exists() for f in area.rglob("*") if f.is_file() and f.suffix in extensions and "📦️packages" not in f.parts)
seen, missing = set(), []
while queue and len(seen) < 4000:
    source = queue.popleft()
    if source in seen: continue
    seen.add(source)
    try: content = source.read_text(encoding="utf-8")
    except (OSError, UnicodeError): continue
    for match in pattern.finditer(content):
        name = match.group(1).split("?", 1)[0].split("#", 1)[0]
        if not name or "*" in name or "$" in name: continue
        target = source.parent.joinpath(name).resolve()
        choices = [target] + [Path(str(target) + ext) for ext in extensions] + [target / ("index" + ext) for ext in extensions]
        if target.suffix in (".js", ".jsx", ".mjs"):
            choices += [target.with_suffix(ext) for ext in (".ts", ".tsx")]
        found = next((p for p in choices if p.is_file()), None)
        if found is None:
            missing.append((str(source.relative_to(root)), content.count("\n", 0, match.start()) + 1, match.group(1), str(target)))
        elif found.suffix in extensions and root in found.parents and "node_modules" not in found.parts and "📦️packages" not in found.parts:
            queue.append(found)
print(f"visited={len(seen)} queued={len(queue)} missing={len(missing)}")
for src, line, spec, target in missing: print(f"{src}:{line} | {spec} | {target}")
