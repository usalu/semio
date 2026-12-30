"""📥️ Writes the hub copies of the hub-newer rows of a diff folder over unchanged local files and keeps backups (argv = diff folder)."""
import hashlib, json, sys
from pathlib import Path

folder = Path(sys.argv[1])
backups = Path(__file__).resolve().parent.parent / "🗑️generated" / "replica-backups"
backups.mkdir(parents=True, exist_ok=True)
for row in json.loads((folder / "index.json").read_text()):
    if not row["hubNewer"]:
        continue
    target = Path(row["path"])
    current = target.read_bytes()
    if hashlib.sha256(current).hexdigest() != row["localSha"]:
        print("CHANGED-SINCE", row["path"])
        continue
    (backups / (hashlib.sha256(row["path"].encode()).hexdigest()[:12] + ".local")).write_bytes(current)
    target.write_bytes((folder / (row["key"] + ".hub")).read_bytes())
    print("WROTE", row["path"])
