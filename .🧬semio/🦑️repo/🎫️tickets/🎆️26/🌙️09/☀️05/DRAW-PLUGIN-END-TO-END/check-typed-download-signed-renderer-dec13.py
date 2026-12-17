"""🧪 Exercise actual signed renderer port attachment without mounting a guest."""
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
name, digest = sys.argv[1:]
assert Path(name).name == name
path = generated / name
assert sha256(path.read_bytes()).hexdigest() == digest
with ZipFile(path) as archive:
    manifest = json.loads(archive.read("stage.json"))
    member, = [name for name in manifest["outputs"] if name.endswith("/🟢️request-service-operation/🟦️.ts")]
    payload = archive.read("tree/" + member)
    assert sha256(payload).hexdigest() == manifest["outputs"][member]
source = payload.decode()
start = source.index("function attachSignedTypedDownloadPorts(")
end = source.index("/** 🔵 Builds requestServiceOperation", start)
with TemporaryDirectory(prefix="signed-renderer-", dir=generated) as scratch:
    root = Path(scratch)
    prefix = "const signedDownloadPresentations = new WeakMap<object, Set<string>>();\n" if "const signedDownloadPresentations =" in source else ""
    (root / "signed.ts").write_text(prefix + "export " + source[start:end])
    (root / "signed.test.ts").write_bytes((ticket / "typed-download-signed-renderer-port-dec13.test.ts").read_bytes())
    subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", "test", "./signed.test.ts"], cwd=root, check=True)
