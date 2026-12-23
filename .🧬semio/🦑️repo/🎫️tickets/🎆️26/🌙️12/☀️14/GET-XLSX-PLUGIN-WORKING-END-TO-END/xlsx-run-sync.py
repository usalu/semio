"""Brings the served browser copy to the TypeScript of the overlay xlsx-next: every source file (ts, tsx, js, mjs, json, css, semio) under the framework and the plugin
tree that differs or is missing is copied; dependencies, caches, build outputs and generated catalogs stay the copy's own (except the staged format claims).
Usage: python -I xlsx-run-sync.py [--dry]"""

import filecmp
import os
import shutil
import sys
from collections import Counter

SOURCE, TARGET = "/Users/ueli/.l/3f08/xlsx-next", "/Users/ueli/.l/3f08/xlsx-run"
SKIPPED = {"node_modules", ".cache", "target", "🤖️generated", "dist", ".venv", ".git", "🗑️generated", ".🧬semio"}
CLAIMS = "✏️s/🧑‍💻dev/🚀️entry/🧭️format-catalog/🤖️generated/stdio-format-claims.json"
copied = Counter()


def take(relative: str) -> None:
    source, target = f"{SOURCE}/{relative}", f"{TARGET}/{relative}"
    if not os.path.isfile(source) or (os.path.isfile(target) and filecmp.cmp(source, target, shallow=False)):
        return
    copied["new" if not os.path.exists(target) else "changed"] += 1
    if "--dry" not in sys.argv:
        os.makedirs(os.path.dirname(target), exist_ok=True)
        shutil.copy(source, target)


for tree in ("🧰️framework", "✏️s"):
    for base, directories, files in os.walk(f"{SOURCE}/{tree}"):
        directories[:] = [name for name in directories if name not in SKIPPED]
        for name in files:
            if name.endswith((".ts", ".tsx", ".js", ".mjs", ".json", ".css", ".semio")):
                take(os.path.relpath(os.path.join(base, name), SOURCE))
take(CLAIMS)
print(dict(copied))
