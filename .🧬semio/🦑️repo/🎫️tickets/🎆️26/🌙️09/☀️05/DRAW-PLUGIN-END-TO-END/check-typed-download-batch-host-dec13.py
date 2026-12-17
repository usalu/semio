"""🧪 Run staged custody and maximum export tests against the common batch policy."""
from pathlib import Path
from zipfile import ZipFile
from hashlib import sha256
from tempfile import TemporaryDirectory
import json
import subprocess
import sys

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
name, digest = sys.argv[1:]
assert Path(name).name == name
path = generated / name
assert sha256(path.read_bytes()).hexdigest() == digest
with ZipFile(path) as archive:
    manifest = json.loads(archive.read("stage.json"))
    def member(suffix):
        path, = [name for name in manifest["outputs"] if name.endswith(suffix)]
        payload = archive.read("tree/" + path)
        assert sha256(payload).hexdigest() == manifest["outputs"][path]
        return payload
    drain = member("/📤️SegmentedDownload/🟦️.ts").replace(b'"@semio-tech/framework/actor/shard-client"', b'"./contract.ts"')
    contract = member("/🔨️modules/🎭️actor/📮️shard-client/📤️segmented-download/🟦️.ts")
    schema = member("/📤️segmented-download/🧬️schema/🔣️.json")
    policy = member("/📤️segmented-download/🧪️tests/🧫️fixtures/🔣️.json")
    custody = member("/📤️SegmentedDownload/typed-custody.test.ts")
with TemporaryDirectory(prefix="batch-", dir=generated) as scratch:
    root = Path(scratch)
    (root / "🟦️.ts").write_bytes(drain)
    (root / "contract.ts").write_bytes(contract)
    (root / "schema.json").write_bytes(schema)
    (root / "policy.json").write_bytes(policy)
    (root / "custody.test.ts").write_bytes(custody)
    (root / "batch.test.ts").write_bytes((ticket / "typed-download-batch-host-dec13.test.ts").read_bytes())
    subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", "test", "./custody.test.ts", "./batch.test.ts"], cwd=root, check=True)
