"""Read-only fold-collision scan of the names under the live cache mounts: python3 -I fold-scan.py ROOT... > fold-scan.json (names only, scandir, no file opened)."""
import json
import os
import sys
import time
import unicodedata

LIMIT = 3_000_000


def fold(name):
    return unicodedata.normalize("NFC", name).lower().upper().lower()


def scan(root):
    groups, entries, truncated, stack = [], 0, False, [root]
    started = time.time()
    while stack and not truncated:
        directory = stack.pop()
        try:
            with os.scandir(directory) as scan_dir:
                rows = list(scan_dir)
        except OSError:
            continue
        seen = {}
        for row in rows:
            entries += 1
            seen.setdefault(fold(row.name), []).append(row.name)
            try:
                if row.is_dir(follow_symlinks=False):
                    stack.append(row.path)
            except OSError:
                pass
        for names in seen.values():
            if len(names) > 1:
                groups.append({"directory": directory, "names": sorted(names)})
        if entries >= LIMIT:
            truncated = True
    return {"root": root, "entries": entries, "truncated": truncated, "seconds": round(time.time() - started, 1), "collisions": groups[:200], "collisionCount": len(groups)}


print(json.dumps({"roots": [scan(root) for root in sys.argv[1:]]}, ensure_ascii=False, indent=1))
