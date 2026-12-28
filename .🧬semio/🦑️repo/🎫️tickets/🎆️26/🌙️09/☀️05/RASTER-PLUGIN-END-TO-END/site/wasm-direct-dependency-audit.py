from functools import lru_cache
import json
from pathlib import Path
import re
import sys

graph = json.loads(Path(sys.argv[1]).read_bytes())
source = Path(sys.argv[2]).resolve()
units = graph["units"]
names = {unit["target"]["name"] for unit in units}
qualified = re.compile(r"(?<![\w:.])(semio_[a-z0-9_]+)::")
paths = re.compile(r'#\s*\[\s*path\s*=\s*"([^"]+)"\s*\]|\binclude!\s*\(\s*"([^"]+)"')
modules = re.compile(r"\bmod\s+([A-Za-z_][A-Za-z_0-9]*)\s*;")
aliases = re.compile(r"\bas\s+(semio_[a-z0-9_]+)\b")


@lru_cache(maxsize=None)
def scan(path):
    text = path.read_text(errors="replace")
    matches = [
        (match.group(1), line_number)
        for line_number, line in enumerate(text.splitlines(), 1)
        if not line.lstrip().startswith("//")
        for match in qualified.finditer(line)
        if match.group(1) in names
    ]
    linked = [(path.parent / (match[1] or match[2])).resolve() for match in paths.finditer(text)]
    declarations = set(modules.findall(text))
    for module in declarations:
        linked.extend((path.parent / (module + ".rs"), path.parent / module / "mod.rs"))
    return matches, linked, declarations | set(aliases.findall(text))


findings = set()
covered = set()
checked = 0
for unit in units:
    if unit["platform"] != "wasm32-wasip2" or unit["mode"] != "build":
        continue
    target = unit["target"]
    root = Path(target["src_path"]).resolve()
    if not root.is_relative_to(source):
        continue
    checked += 1
    allowed = {target["name"], *(edge["extern_crate_name"] for edge in unit["dependencies"])}
    pending = [root]
    files = set()
    refs = []
    while pending:
        path = pending.pop()
        if path in files or not path.is_relative_to(source) or "🧪️tests" in path.parts or not path.is_file():
            continue
        files.add(path)
        matches, links, locals_ = scan(path)
        allowed.update(locals_)
        pending.extend(links)
        refs.extend((name, path, line) for name, line in matches)
    covered.update(files)
    for name, path, line in refs:
        if name not in allowed:
            findings.add((target["name"], name, path.relative_to(source).as_posix(), line))

print(f"{checked} WASI build units; {len(covered)} reachable files; {len(findings)} candidates.")
if len(sys.argv) > 3:
    Path(sys.argv[3]).write_text("\n".join(f"{owner} {dependency} {path}:{line}" for owner, dependency, path, line in sorted(findings)) + "\n")
selected = [row for row in sorted(findings) if any(name in row[0] for name in ("plugin_instance", "document_media", "hub_raster", "artifact_raster"))]
for owner, dependency, path, line in selected[:80]:
    print(f"{owner} {dependency} {path}:{line}")
print(f"{len(selected)} candidates in the Raster and plugin instance subset.")
