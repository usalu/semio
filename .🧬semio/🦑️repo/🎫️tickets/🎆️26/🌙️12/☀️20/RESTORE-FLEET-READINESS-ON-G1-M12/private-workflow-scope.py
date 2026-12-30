"""🔒 Inspect the restored custody rules for private tool paths anywhere in the checkout."""

import hashlib
import json
import os
from pathlib import Path
import stat
import time

HERE = Path(__file__).parent
ORIGINAL = Path.home() / ".local/share/semio/replica-recovery/g1-m12-20261227-lost-delta-0328/b/000000000000"
EXPECTED = "321dffcb77a68a6c079d35da12944866b895b4cc9fb3b1fae72fe9468c7eafeb"


def main():
    """🧭 Scan real local paths without inspecting matched private file contents."""
    data = ORIGINAL.read_bytes()
    if hashlib.sha256(data).hexdigest() != EXPECTED:
        raise ValueError("the archived exclude rules have changed")
    rows = [line for line in data.decode().splitlines() if line and not line.startswith("#")]
    if len(rows) != 10 or any(not row.startswith("**/.claude/") for row in rows):
        raise ValueError("unexpected archive rule syntax")
    names = {row.removeprefix("**/.claude/").rstrip("/") for row in rows}
    if any(part in {"", ".", ".."} for name in names for part in name.split("/")):
        raise ValueError("unsafe rule target")
    root = Path.cwd()
    hits = []
    visited = 0
    denied = 0
    errors = 0
    complete = True
    deadline = time.monotonic() + 55
    def failure(_):
        nonlocal errors
        errors += 1
    for folder, dirs, files in os.walk(root, followlinks=False, onerror=failure):
        current = Path(folder)
        if current == root:
            dirs[:] = [name for name in dirs if name not in {".cache", ".git"}]
        visited += 1
        if visited % 256 == 0 and time.monotonic() > deadline:
            complete = False
            break
        if ".claude" in dirs or ".claude" in files:
            base = current / ".claude"
            if base.is_symlink() or not base.is_dir():
                denied += 1
                continue
            for name in names:
                path = base / name
                if any((base.joinpath(*name.split("/")[:n])).is_symlink()
                       for n in range(1, len(name.split("/")))):
                    denied += 1
                    continue
                try:
                    info = path.lstat()
                except FileNotFoundError:
                    continue
                if stat.S_ISDIR(info.st_mode):
                    category = "directory"
                elif stat.S_ISREG(info.st_mode):
                    category = "file"
                else:
                    category = "special"
                hits.append({"path": path.relative_to(root).as_posix(), "category": category})
    result = {"rulesSha256": EXPECTED, "visitedDirectories": visited, "complete": complete,
              "permissionOrTraversalErrors": errors, "unfollowedBoundaries": denied, "hits": hits,
              "scope": "physical checkout, excluding root Git metadata and replica cache"}
    with (HERE / "🗑️generated" / "private-workflow-scope-0644.json").open("x", encoding="utf-8") as file:
        json.dump(result, file, ensure_ascii=False, indent=1)
    print(json.dumps({key: value for key, value in result.items() if key != "hits"} | {"matches": len(hits)}))


if __name__ == "__main__":
    main()
