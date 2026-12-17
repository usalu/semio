"""🧪 Exercise the staged signed and ordinary actor job grant logic."""
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ticket = Path(__file__).parent.resolve()
stage = ticket / "🗑️generated" / "wgpu-typed-download-actor-funds-dec13.zip"
assert sha256(stage.read_bytes()).hexdigest() == "178b7bf440a90ce6a21c5cd81add4c8a483676c85ecc2cdbe48d2b7e2b3eb334"
funding, signed = json.loads((ticket / "typed-download-funded-host-ports-dec13.json").read_text())
with ZipFile(stage) as archive:
    manifest = json.loads(archive.read("stage.json"))
    entries = [archive.read("tree/" + path) for path in (funding, signed)]
    assert all(sha256(data).hexdigest() == manifest["outputs"][path] for path, data in zip((funding, signed), entries, strict=True))
    assert b'driver().readTypedDownload(args[0])' in entries[1]
    assert b'driver().retireTypedDownload(args[0])' in entries[1]
    source = entries[0].decode()
root = Path.cwd()
source = re.sub(r'from "(\./[^"]+)"', lambda match: "from " + json.dumps(str((root / funding).parent / match[1]), ensure_ascii=False), source)
with TemporaryDirectory(prefix="typed-funds-", dir=stage.parent) as temp:
    directory = Path(temp)
    (directory / "funds.ts").write_text(source)
    (directory / "funds.test.ts").write_bytes((ticket / "typed-download-funded-actor-dec13.test.ts").read_bytes())
    subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", "test", "./funds.test.ts"], cwd=directory, check=True)
