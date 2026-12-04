"""🔐 Fetch and verify the official reference Dev Container CLI used by the private guest."""
from base64 import b64encode
from hashlib import sha512
import io
import json
from pathlib import Path, PurePosixPath
import tarfile
from urllib.request import urlopen

ticket = Path(__file__).parent
pin = json.loads((ticket / "devcontainer-cli-pin.json").read_bytes())
with urlopen(pin["url"], timeout=45) as response:
    wire = response.read(8 * 1024**2 + 1)
assert 0 < len(wire) <= 8 * 1024**2 and b64encode(sha512(wire).digest()).decode() == pin["sha512"]
with tarfile.open(fileobj=io.BytesIO(wire), mode="r:gz") as archive:
    entries = archive.getmembers()
    assert 0 < len(entries) <= 100 and sum(entry.size for entry in entries) <= 24 * 1024**2
    for entry in entries:
        parts = PurePosixPath(entry.name).parts
        assert parts[0] == "package" and ".." not in parts and (entry.isfile() or entry.isdir())
    with archive.extractfile("package/package.json") as descriptor:
        metadata = json.load(descriptor)
    assert metadata["name"] == "@devcontainers/cli" and metadata["version"] == pin["version"]
    assert metadata["bin"]["devcontainer"] == "devcontainer.js" and not metadata.get("dependencies")
output = ticket / "🗑️generated" / "devcontainer-cli.tgz"
output.write_bytes(wire)
print(pin["version"], len(wire))
