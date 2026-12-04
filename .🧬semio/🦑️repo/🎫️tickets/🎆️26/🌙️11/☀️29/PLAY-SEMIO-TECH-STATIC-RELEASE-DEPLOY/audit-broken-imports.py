import os, re, sys, json
from pathlib import Path

ROOT = Path(sys.argv[1] if len(sys.argv) > 1 else "/Users/ueli/Documents/semio")
TOPS = ["🧰️framework", "🏢️semio-tech", "🌎️hub", "✏️s"]
SKIP = {"node_modules", ".cache", "dist", "🤖️generated", "🗑️generated", ".git", "target"}
EXTS = (".ts", ".tsx", ".mts", ".mjs", ".js")
PATTERN = re.compile(r"""^(?:import|export)\b[^;"'`]*?(?:from\s*)?["'](\.{1,2}/[^"'$\\]+)["']|^\}\s*from\s*["'](\.{1,2}/[^"'$\\]+)["']""", re.M)
GENERATED = ("flow_core.js", "🤖️generated/", "🕸️bindings/", "🪞️vendor/")
CANDIDATES = ["", ".ts", ".tsx", ".mts", ".mjs", ".js", ".json", "/index.ts", "/index.tsx", "/🟦️.ts", "/🟦️.tsx", "/📦️index.tsx", "/📦️index.ts"]

def files():
    for top in TOPS:
        for dirpath, dirnames, filenames in os.walk(ROOT / top):
            dirnames[:] = [d for d in dirnames if d not in SKIP]
            for name in filenames:
                if name.endswith(EXTS) and not name.endswith(".d.ts"):
                    yield Path(dirpath) / name
    yield ROOT / "📜️script.ts"

def resolves(base: Path, spec: str) -> bool:
    target = (base.parent / spec.split("?")[0])
    return any(Path(str(target) + suffix).exists() for suffix in CANDIDATES)

broken = []
for path in files():
    try:
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError):
        continue
    for groups in PATTERN.findall(text):
        spec = next(g for g in groups if g)
        if any(marker in spec for marker in GENERATED):
            continue
        if not resolves(path, spec):
            broken.append({"importer": str(path.relative_to(ROOT)), "specifier": spec})
json.dump(broken, sys.stdout, ensure_ascii=False, indent=1)
