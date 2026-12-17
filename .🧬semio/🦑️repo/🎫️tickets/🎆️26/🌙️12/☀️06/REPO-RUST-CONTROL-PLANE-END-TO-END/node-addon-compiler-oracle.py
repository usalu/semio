"""🧪 Check portable addon compiler routes with Python’s standard path implementation."""

import json
from pathlib import Path, PurePosixPath, PureWindowsPath
import sys


def resolve(row):
    """🔍 Resolve the fixture’s inherited authority, executable search and bootstrap."""
    windows = row["platform"] == "win32"
    path = PureWindowsPath if windows else PurePosixPath
    env = {key.upper() if windows else key: value for key, value in row["env"].items()}
    repo = env.get("SEMIO_TOOL_REPO") or env.get("SEMIO_REPO_BINARY")
    if not repo:
        native = "repo.exe" if windows else "repo"
        available = set(map(path, row["executables"]))
        candidates = [path(part, native) for part in env.get("PATH", "").split(";" if windows else ":") if part]
        invalid = set(map(path, row.get("invalid", [])))
        repo = next((str(candidate) for candidate in candidates if candidate in available), None)
        if not repo:
            repo = next((str(candidate) for candidate in candidates if candidate in invalid), None)
    if repo:
        return [repo, "tools", "exec", "rustc", "--"]
    return [row["bootstrap"]] if row["bootstrap"] else None


fixtures = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
for row in fixtures:
    actual = resolve(row)
    assert actual == row["expected"], (row["id"], actual, row["expected"])
print(f"{len(fixtures)} compiler routes matched Python")
