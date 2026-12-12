"""🧪️ Verify the replacement BIM worker executable and replay its dispatch challenge."""

import argparse
import hashlib
import json
import mmap
import os
from pathlib import Path
import re
import secrets
import subprocess
import sys


def require(condition, message):
    if not condition:
        raise SystemExit(message)


cli = argparse.ArgumentParser(description=__doc__)
cli.add_argument("source_digest")
cli.add_argument("source_root", type=Path)
cli.add_argument("previous_generation")
options = cli.parse_args()
hex_digest = re.compile(r"[0-9a-f]{64}")
require(hex_digest.fullmatch(options.source_digest), "Invalid expected source digest")
require(hex_digest.fullmatch(options.previous_generation), "Invalid previous generation")

base = Path.home() / ".local/share/semio/repo"
pointer_file = base / "current.json"
pointer = pointer_file.read_bytes()
active = json.loads(pointer)
generation = active["generation"]
require(hex_digest.fullmatch(generation) and active["version"] == 1, "Invalid active generation")
if generation == options.previous_generation:
    print(json.dumps({"state": "awaiting-release", "generation": generation}))
    sys.exit(3)

directory = base / "g" / generation
exe = directory / "repo"
pair = json.loads((directory / "pair.json").read_bytes())
receipt = json.loads((directory / "release-source.json").read_bytes())
require(receipt["version"] == 1 and pair["version"] == 1, "Unsupported release receipt")
require(receipt["source"] == options.source_digest, "Installed worker has a different release source")
registry = (options.source_root / "🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json").read_bytes()
with exe.open("rb") as binary:
    with mmap.mmap(binary.fileno(), 0, access=mmap.ACCESS_READ) as mapped:
        digest = hashlib.sha256(mapped).hexdigest()
        require(mapped.find(registry) >= 0, "Installed worker has a different tool registry")
        require(receipt["binary"] == {"name": exe.name, "sha256": digest, "bytes": len(mapped)}, "Release binary mismatch")
require(pair["frontend"] == digest, "Installed pair does not match binary")
require(pointer_file.read_bytes() == pointer, "Active release changed during verification")

challenge = secrets.token_hex(16)
probe = subprocess.run(
    [str(exe), "tools", "exec", "--light", "bun", "--", "-e", "process.stdout.write(process.argv.at(-1))", challenge],
    check=False,
    capture_output=True,
    env={**os.environ, "SEMIO_REPO_SELF_REINSTALL": "off"},
    timeout=45,
)
require(probe.returncode == 0, f"Installed worker tool dispatch failed with status {probe.returncode}")
require(probe.stdout == challenge.encode(), "Installed worker returned an incorrect dispatch response")
require(pointer_file.read_bytes() == pointer, "Active release changed during dispatch")
print(json.dumps({"state": "ready", "generation": generation, "binary": str(exe), "sha256": digest, "source": receipt["source"], "observation": receipt["observation"]}))
