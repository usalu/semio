"""🔗 Independently check the guest overlay's managed workspace link selection."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
fixture = json.loads((ticket / "linux-pristine-links.json").read_bytes())
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as directory:
    sandbox = Path(directory).resolve()
    guest = sandbox / "guest"
    guest.mkdir()
    (guest / "package.json").write_text(json.dumps({"workspaces": fixture["workspaces"]}))
    for row in fixture["links"]:
        entry = guest / row["path"]
        entry.parent.mkdir(parents=True, exist_ok=True)
        entry.symlink_to(sandbox / row["target"])
    result = subprocess.run([sys.argv[1], ticket / "linux-pristine-isolate.mjs",
                             guest, sandbox / "host"], capture_output=True, check=True, text=True, timeout=10)
    masked = [row["path"] for row in fixture["links"] if row["masked"]]
    assert json.loads(result.stdout) == masked
    for row in fixture["links"]:
        entry = guest / row["path"]
        if row["masked"]:
            assert not os.path.lexists(entry)
        else:
            assert os.readlink(entry) == str(sandbox / row["target"])
print("Only the expected foreign managed link for each declared workspace was masked")
