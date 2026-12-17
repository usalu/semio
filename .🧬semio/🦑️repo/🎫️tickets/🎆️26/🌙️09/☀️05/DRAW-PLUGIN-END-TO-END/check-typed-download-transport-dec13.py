"""🧪 Exercise actual actor receipt settlement and renderer ownership in one controlled test."""
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
funds, _ = json.loads((ticket / "typed-download-funded-host-ports-dec13.json").read_text())
renderer = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📤️SegmentedDownload/🟦️.ts"
if len(sys.argv) > 1:
    name = sys.argv[2] if len(sys.argv) > 2 else "wgpu-typed-download-transport-guarded-dec13.zip"
    assert Path(name).name == name
    actor_stage = host_stage = generated / name
    actor_hash = host_hash = sys.argv[1]
else:
    actor_stage = generated / "wgpu-typed-download-actor-funds-dec13.zip"
    host_stage = generated / "wgpu-draw-typed-host-custody-dec13.zip"
    actor_hash = "178b7bf440a90ce6a21c5cd81add4c8a483676c85ecc2cdbe48d2b7e2b3eb334"
    host_hash = "bb6e0cc82d3a79660849528aa7445ab4139204713abc9f08087ffe24dba922d3"
assert sha256(actor_stage.read_bytes()).hexdigest() == actor_hash
assert sha256(host_stage.read_bytes()).hexdigest() == host_hash

with ZipFile(actor_stage) as archive:
    manifest = json.loads(archive.read("stage.json"))
    actor = archive.read("tree/" + funds)
    assert sha256(actor).hexdigest() == manifest["outputs"][funds]
with ZipFile(host_stage) as archive:
    host = archive.read("tree/" + renderer)
    if actor_stage == host_stage:
        assert sha256(host).hexdigest() == manifest["outputs"][renderer]
    else:
        assert sha256(host).hexdigest() == "145d0b304d08035be2859c62969659a4d15641592f3dd18243358f9ef77f05ec"
root = Path.cwd()
actor = re.sub(r'from "(\./[^"]+)"', lambda match: "from " + json.dumps(str((root / funds).parent / match[1]), ensure_ascii=False), actor.decode())
host = host.replace(b'"@semio-tech/framework/actor/shard-client"', b'"./contract.ts"')
contract = root / "🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📤️segmented-download/🟦️.ts"
with TemporaryDirectory(prefix="typed-transport-", dir=generated) as scratch:
    directory = Path(scratch)
    (directory / "funds.ts").write_text(actor)
    (directory / "drain.ts").write_bytes(host)
    (directory / "contract.ts").write_bytes(contract.read_bytes())
    (directory / "transport.test.ts").write_bytes((ticket / "typed-download-transport-dec13.test.ts").read_bytes())
    subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", "test", "./transport.test.ts"], cwd=directory, check=True)
