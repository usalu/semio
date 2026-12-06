"""🧪 Run the three focused owned byte readers through their Cargo workspaces."""

import os
from pathlib import Path
import subprocess
import sys


ticket = Path(__file__).resolve().parent
launcher = ticket / "verify-native.py"
for name, manifest, lock, packages in (
    ("graph-owned-framework-tests", "🧰️framework/Cargo.toml", "graph-owned-framework-lock", ("semio-framework-filesystem-workspace",)),
    ("graph-owned-repository-tests", "Cargo.toml", None, ("semio-framework-repo-graph-registry", "semio-framework-repo-cache-store")),
):
    options = dict(os.environ, SEMIO_TICKET_MANIFEST=manifest)
    if lock is not None:
        options["SEMIO_TICKET_LOCK"] = lock
    else:
        options.pop("SEMIO_TICKET_LOCK", None)
    arguments = [item for package in packages for item in ("-p", package)]
    result = subprocess.run([sys.executable, launcher, name, "test", "--locked", *arguments, "--lib"], env=options)
    result.check_returncode()
