from pathlib import Path
import re
import sys
import tomllib


PATHS = re.compile(r'#\[path\s*=\s*"([^"]+)"\]|\binclude(?:_str|_bytes)?!\(\s*"([^"]+)"')


def closure(entry):
    pending = [entry.resolve()]
    sources = {}
    while pending:
        path = pending.pop()
        if path in sources or "🧪️tests" in path.parts:
            continue
        data = path.read_bytes()
        sources[path] = data
        for module, include in PATHS.findall(data.decode()):
            pending.append((path.parent / (module or include)).resolve())
    return sources


current = Path(sys.argv[1])
previous_size = int(sys.argv[2])
manifest = tomllib.loads((current.parent / "📦️packages/🦀️rust/Cargo.toml").read_text())
limit = manifest["package"]["metadata"]["semio"]["rust-source-boundary"]
sources = closure(current)
size = sum(map(len, sources.values()))
assert len(sources) <= limit["maxSourceFiles"]
assert previous_size > limit["maxSourceBytes"] >= size
print(f"{len(sources)} files, {previous_size} -> {size} bytes")
