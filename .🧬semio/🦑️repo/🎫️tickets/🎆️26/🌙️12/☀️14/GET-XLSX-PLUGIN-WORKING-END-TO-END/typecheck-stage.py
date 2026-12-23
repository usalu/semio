"""Type checks the TypeScript of one stage against live and fails on every error live does not have, without touching the live tree.

Copies the stage over an overlay that holds a current full tree (refresh it with rsync first), runs the native compiler single
threaded over exactly the stage's TypeScript files and what they import, once on the overlay and once on the same files live, and
compares the errors by file, code and message. About 1.7 GB of memory and 10 s per run for 130 files.

Usage: python typecheck-stage.py STAGE OVERLAY [LIVE]"""

import collections
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

stage, overlay = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
live = Path(sys.argv[3]).resolve() if len(sys.argv) > 3 else Path(__file__).resolve().parents[7]
files = []
for relative in json.loads((stage / "stage.json").read_text(encoding="utf-8"))["bases"]:
    source = stage / "tree" / relative
    if source.exists() and relative.endswith((".ts", ".tsx", ".json")):
        (overlay / relative).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(source, overlay / relative)
    if relative.endswith((".ts", ".tsx")) and (overlay / relative).exists():
        files.append(relative)
compiler = next((overlay / "node_modules" / "@typescript").glob("typescript-*/lib/tsc*"))


def errors(root: Path, config: Path) -> collections.Counter:
    options = {"noEmit": True, "incremental": False, "types": ["node", "bun", "react", "react-dom"], "typeRoots": [str(root / "node_modules" / "@types")]}
    listed = [str(root / relative) for relative in files if (root / relative).exists()]
    config.write_text(json.dumps({"extends": str(root / "tsconfig.json"), "compilerOptions": options, "include": [], "files": listed}, ensure_ascii=False), encoding="utf-8")
    try:
        run = subprocess.run([str(compiler), "-p", str(config), "--singleThreaded", "--pretty", "false"], cwd=root, capture_output=True, encoding="utf-8", env={**os.environ, "GOMEMLIMIT": "2500MiB"})
    finally:
        config.unlink()
    found = collections.Counter()
    for line in run.stdout.splitlines():
        match = re.match(r"(.*?)\(\d+,\d+\): error (TS\d+): (.*)", line)
        if match:
            path = os.path.normpath(os.path.join(root, match[1]))
            # the compiler lists the members of a long union in an order that differs from run to run
            message = re.sub(r"""'"[^']*'""", "'…'", re.sub(r"typeof import\(.*", "typeof import(…)", re.sub(r'import\("[^"]*"\)\.', "", match[3])))
            found[(os.path.relpath(path, root), match[2], message)] += 1
    if run.returncode != 0 and not found:
        raise SystemExit(f"the compiler failed without a type error: {run.stdout[:800]} {run.stderr[:800]}")
    return found


with tempfile.TemporaryDirectory() as temporary:
    staged = errors(overlay, overlay / "tsconfig.stage.json")
    current = errors(live, Path(temporary) / "tsconfig.live.json")
new = staged - current
for (path, code, message), count in sorted(new.items()):
    print(f"NEW {path} {code} x{count} {message[:200]}")
print(f"{len(files)} files: {sum(staged.values())} errors with the stage, {sum(current.values())} live, {sum(new.values())} new")
raise SystemExit(1 if new else 0)
