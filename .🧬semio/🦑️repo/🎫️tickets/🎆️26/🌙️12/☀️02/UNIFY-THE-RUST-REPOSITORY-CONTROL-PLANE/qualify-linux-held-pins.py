"""🐧 Run the checkout and opened-record tests through a capacity-controlled Linux guest."""
import json
import os
from pathlib import Path
import subprocess

ticket = Path(__file__).resolve().parent
receipt = ticket / "🗑️generated/routes/lease-duplicate-linux.json"
inputs = json.loads(receipt.read_text())["checkoutInputs"]
env = dict(os.environ, SEMIO_CROSS_CARGO=next(p for p in inputs if p.endswith("/bin/cargo")),
           CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=next(p for p in inputs if p.endswith("/rust-lld")))
for mode in ("held-pins", "record-length"):
    subprocess.run(["repo", "--lang=en", "capacity", "run", "--memory=1536", "--jobs=1", "--",
                    "repo", "--lang=en", "tools", "exec", "--light", "python", "--",
                    ticket / "run-linux-owned-child-guest.py", mode], check=True, env=env)
