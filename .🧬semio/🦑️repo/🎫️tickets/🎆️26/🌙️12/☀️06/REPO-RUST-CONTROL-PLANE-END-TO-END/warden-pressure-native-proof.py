"""Verify the machine-owned Warden loop and consume its checkpoint with the native schema validator."""

from hashlib import file_digest
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


ticket = Path(__file__).parent.resolve()
bun, compiler, sdk, capsule, warden = (Path(arg).resolve(strict=True) for arg in sys.argv[1:])
roster = json.loads((capsule / "evidence.json").read_bytes())["files"]
files = capsule / "files"
externs = []
for name in ("serde_json", "semio_framework_schema_validator"):
    archive, = files.glob(f"lib{name}-*.rlib")
    for path in (archive.with_suffix(".rmeta"), archive):
        with path.open("rb") as stream:
            assert not path.is_symlink() and file_digest(stream, "sha256").hexdigest() == roster[path.name]
        externs.append(f"--extern={name}={path}")

with tempfile.TemporaryDirectory(prefix="pressure-checkpoint-", dir=ticket / "🗑️generated") as temporary:
    directory = Path(temporary)
    environment = dict(os.environ, SDKROOT=str(sdk), TMPDIR=temporary, TMP=temporary, TEMP=temporary)
    subprocess.run([bun, ticket / "warden-pressure-loop-probe.ts", warden, directory], env=environment, check=True, timeout=15)
    checkpoint, = directory.glob("pressure-checkpoint-*.json")
    target_lib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
    linker = target_lib.parent / "bin/rust-lld"
    output = directory / "schema-probe"
    subprocess.run([compiler, "--edition=2021", "-Zunstable-options", "-Clinker-flavor=darwin-lld",
                    f"-Clinker={linker}", f"-Ldependency={files}", *externs,
                    ticket / "warden-pressure-schema-probe.rs", "-o", output], check=True, env=environment)
    subprocess.run([output, warden / "🧬️schema/🔣️.json", checkpoint], check=True, env=environment)
