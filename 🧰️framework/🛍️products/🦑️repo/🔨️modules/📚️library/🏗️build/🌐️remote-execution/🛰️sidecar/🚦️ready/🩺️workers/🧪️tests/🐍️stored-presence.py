"""📂 Verify real synthetic fleet worker presence with pathlib and the origin grammar."""
import json
from pathlib import Path
import re
import sys

base = Path(sys.argv[1]) / "v1" / "origins"
pattern = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]{0,63}")
print(json.dumps(any(entry.is_dir() and not entry.is_symlink() and pattern.fullmatch(entry.name)
                     and not entry.name.endswith("-server") for entry in base.iterdir())))
