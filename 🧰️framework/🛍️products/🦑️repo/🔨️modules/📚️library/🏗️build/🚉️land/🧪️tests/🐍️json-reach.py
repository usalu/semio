"""📐 Verify exact reached JSON files independently with Python's filesystem."""
from json import dumps, loads
from os.path import abspath, relpath
from pathlib import Path
from sys import argv

root = Path(argv[1]).absolute()
fixture = loads(Path(argv[2]).read_text(encoding="utf-8"))
rows = []
for importer in fixture["reached"]:
    for specifier in fixture["literalJson"].get(importer, []):
        target = Path(abspath(root / Path(importer).parent / specifier.split("?")[0].split("#")[0]))
        if not target.is_relative_to(root) or not target.is_file():
            rows.append({"file": importer, "specifier": specifier, "path": Path(relpath(target, root)).as_posix()})
print(dumps(rows))
