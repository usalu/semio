"""🔌 Route an existing dangling workspace link through a prepared bootstrap directory."""

import os
from pathlib import Path
import sys


root = Path(sys.argv[1]).resolve(strict=True)
stage = Path(sys.argv[2]).resolve(strict=True)
old = root / "node_modules"
saved = stage / "original-root-link"
bootstrap = stage / "node_modules"
expected = root / ".cache/b/d/m/j/82816453106c24a5663a/node_modules"
if not old.is_symlink() or old.exists() or Path(os.readlink(old)) != expected:
    raise SystemExit("The exact dangling dependency link is required")
if "🗑️generated" not in stage.parts or saved.is_symlink() or saved.exists():
    raise SystemExit("A clean ticket-local link backup is required")
if not (bootstrap / "typescript" / "package.json").is_file() or not (bootstrap / "@semio-tech" / "process").is_symlink():
    raise SystemExit("The locked bootstrap and its workspace aliases are required")
if not old.is_symlink() or old.exists() or Path(os.readlink(old)) != expected:
    raise SystemExit("The workspace link changed before activation")
os.rename(old, saved)
try:
    os.symlink(bootstrap, old, target_is_directory=True)
except OSError:
    if not os.path.lexists(old):
        os.rename(saved, old)
    raise
print(f"Retained the previous workspace link at {saved}")
