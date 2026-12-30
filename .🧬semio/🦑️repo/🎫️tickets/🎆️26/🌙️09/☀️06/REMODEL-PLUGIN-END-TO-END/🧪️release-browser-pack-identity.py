import gzip
import hashlib
import json
import os
from pathlib import Path
import random
import subprocess
import tempfile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "🔌️plugin-modules/📸️remodel/semio_hub_remodel_component.core.wasm"
worker = "🔌️plugin-modules/🧵️shard/🟨️shard-worker.js"
raw = b"\0asm\x01\0\0\0" + random.Random(731).randbytes(1_100_000)
digest = hashlib.sha256(raw).hexdigest()

with tempfile.TemporaryDirectory(dir=generated, prefix="pack-core-identity-") as work:
    for label, payload, expected in (
        ("raw", raw, digest),
        ("gzip", gzip.compress(raw), digest),
        ("rejected", raw, "0" * 64),
    ):
        directory = Path(work) / label
        core = name + (".gz.bin" if label == "gzip" else "")
        for path, content in ((core, payload), (worker, b"// createPackedCoreLoaderV1 semio-packed:")):
            target = directory / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(content)
        command = ["repo", "tools", "exec", "--light", "bun", "--", str(ticket / "📜️release-browser-pack.ts"), str(directory)]
        result = subprocess.run(command, env={**os.environ, "SEMIO_REMODEL_EXPECTED_CORE_SHA256": expected}, capture_output=True, text=True)
        if label == "rejected":
            assert result.returncode != 0 and "differs from the verified native release" in result.stdout + result.stderr
        else:
            assert result.returncode == 0, result.stdout + result.stderr
        row, = json.loads((directory / "🧾️packed.json").read_bytes())["files"]
        assert row["path"] == core and row["sha256"] == digest
        restored = gzip.decompress(b"".join((directory / part["path"]).read_bytes() for part in row["parts"]))
        assert restored == raw
        print(label, "verified")
