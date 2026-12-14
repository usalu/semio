from pathlib import Path
from tempfile import TemporaryDirectory
import json, stat
here = Path(__file__).parent
rows = json.loads((here / "boot-image-custody-cases-dec13.json").read_text())["cases"]
with TemporaryDirectory(dir=here / "🗑️generated") as tmp:
    root = Path(tmp)
    for row in rows:
        path = root / row["path"]
        if row["kind"] == "directory":
            path.mkdir(parents=True)
        try:
            info = path.lstat()
            absent = False
            regular = stat.S_ISREG(info.st_mode)
        except FileNotFoundError:
            absent, regular = True, False
        managed = path.is_relative_to(root / "scratch") and path.name == "fixed.dmg"
        assert (managed and absent and not regular) == row["detach"], row["name"]
print(f"{len(rows)} lstat cases passed")
