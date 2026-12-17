"""🚧 Compile the exact consent door laws against the retained release archives."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
repo = Path.cwd()
archive_root = (ticket / "🗑️generated/ia-U7YPEZ/files").resolve(strict=True)
consent = repo / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🚧️blocked"
compiler = Path(sys.argv[1]).resolve(strict=True)
sdk = Path(sys.argv[2]).resolve(strict=True)
evidence = json.loads((archive_root.parent / "evidence.json").read_text())
serde = "libserde_json-456b6909a53a04c5"
assert serde + ".rlib" in evidence["files"]
with tempfile.TemporaryDirectory(prefix="c", dir=ticket / "🗑️generated") as work:
    temporary = Path(work).resolve()
    exe = temporary / "consent"
    env = {**os.environ, "SDKROOT": str(sdk), "CARGO_MANIFEST_DIR": str(consent / "📦️packages/🦀️rust"),
           "TMPDIR": str(temporary), "TMP": str(temporary), "TEMP": str(temporary)}
    syslib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
    command = [compiler, "--test", "--edition=2021", "--crate-name", "consent_law", consent / "🦀️.rs", "-o", exe, f"-Ldependency={archive_root}",
               "-Zunstable-options", "-Clinker-flavor=darwin-lld", "-Clinker=" + str(syslib.parent / "bin/rust-lld")]
    for extension in (".rlib", ".rmeta"):
        command.append(f"--extern=serde_json={archive_root / (serde + extension)}")
    subprocess.run(command, env=env, check=True)
    subprocess.run([exe, "--nocapture", *sys.argv[3:]], env=env, check=True)
