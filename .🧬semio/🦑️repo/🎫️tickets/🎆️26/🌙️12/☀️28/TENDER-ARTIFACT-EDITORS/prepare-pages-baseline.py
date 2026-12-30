import hashlib
import json
from pathlib import Path
import re
import sys

ticket = Path(__file__).resolve().parent
checkout = Path(sys.argv[1]).resolve(strict=True)
assert (checkout / "CNAME").read_text().strip() == "tender.semio-tech.com"
report = (ticket / "verification.md").read_text()
files = []
for name, checksum in re.findall(r"^\| ([^|/]+) \| ([a-f0-9]{64}) \|$", report, re.M):
    path = checkout / name
    assert path.is_file() and not path.is_symlink(), name
    contents = path.read_bytes()
    assert hashlib.sha256(contents).hexdigest() == checksum, name
    files.append(dict(path=name, bytes=len(contents), sha256=checksum))
assert len(files) == 15 and len({file["path"] for file in files}) == 15
output = ticket / "🗑️generated"
output.mkdir(exist_ok=True)
(output / "standalone-baseline.json").write_text(json.dumps(dict(version=1, host="tender.semio-tech.com", files=files), indent=2) + "\n")
