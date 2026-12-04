import json
import os
from pathlib import Path
import shutil
import stat
import tempfile

root = Path(__file__).parent
cases = json.loads((root / "lease-namespace-identity-cases.json").read_text())
scratch = root / "🗑️generated"
scratch.mkdir(exist_ok=True)

def inspect(path):
    try:
        s = path.lstat()
    except FileNotFoundError:
        return None
    return (stat.S_ISDIR(s.st_mode), s.st_dev, s.st_ino)

for case in cases:
    with tempfile.TemporaryDirectory(prefix="lns-", dir=scratch) as name:
        base = Path(name)
        data = base / "data"
        before_kind, action = case["before"], case["during"]
        if before_kind == "directory": data.mkdir()
        elif before_kind == "file": data.write_text("x")
        elif before_kind == "symlink": data.symlink_to(base, target_is_directory=True)
        before = inspect(data)
        if before is None or not before[0]:
            actual = "unavailable"
        elif action == "error":
            actual = "callback-error"
        else:
            if action in ("replace", "remove", "symlink"):
                data.rename(base / "previous")
                if action == "replace": data.mkdir()
                if action == "symlink": data.symlink_to(base / "previous", target_is_directory=True)
            if action == "cancel": actual = "cancelled"
            elif action == "image-fail": actual = "image-error"
            else:
                after = inspect(data)
                actual = "accepted" if after is not None and after[0] and before[1:] == after[1:] else "changed"
        assert actual == case["outcome"], (case, actual)
        print(case["name"], actual)
print(f"{len(cases)} physical/oracle cases passed")
