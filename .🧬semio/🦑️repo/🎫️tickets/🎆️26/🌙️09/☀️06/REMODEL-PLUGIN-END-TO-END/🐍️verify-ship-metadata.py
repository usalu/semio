"""🧪️ Verifies that updating the Pages build keeps checkout-owned files."""
import hashlib
import json
import subprocess
import sys
from pathlib import Path
from tempfile import mkdtemp

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
work = Path(mkdtemp(prefix="ship-metadata-", dir=generated))
checkout = work / "remodel.semio-tech.com"
candidate = work / "candidate"
previous = {
    "CNAME": b"remodel.semio-tech.com\n",
    "README.md": b"checkout-owned instructions\n",
    "index.html": b"previous app",
    "old.js": b"previous asset",
}
following = {
    "CNAME": previous["CNAME"],
    "index.html": b"next app",
    "new.js": b"next asset",
}

for folder, files in ((checkout, previous), (candidate, following)):
    folder.mkdir(parents=True, exist_ok=True)
    for path, data in files.items():
        (folder / path).write_bytes(data)


def audit(path, files):
    """📋️ Writes the digest roster the installer consumes."""
    inventory = [{"path": name, "sha256": hashlib.sha256(data).hexdigest()} for name, data in files.items()]
    path.write_text(json.dumps({"inventory": inventory}), encoding="utf-8")
    return path


old = audit(work / "previous.json", previous)
new = audit(work / "following.json", following)
command = [sys.executable, "-I", ticket / "🐍️ship-update.py", old, new, candidate, checkout]
subprocess.run([*command, "--apply"], check=True)
actual = {file.name: file.read_bytes() for file in checkout.iterdir()}
assert actual == {**following, "README.md": previous["README.md"]}, actual
plan = subprocess.check_output(command, text=True)
assert json.loads(plan)["write"] == json.loads(plan)["remove"] == 0, plan
