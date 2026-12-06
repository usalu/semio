"""🚪 Link the production standalone entrypoint against one actual CLI Cargo artifact."""

import hashlib
import json
from pathlib import Path
import subprocess
import sys

source_root, library, output = (Path(arg).resolve() for arg in sys.argv[1:])
assert library.name.startswith("libsemio_framework_repo_dashboard-") and library.suffix == ".rlib", library
source = source_root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🚪️entrypoint/🦀️.rs"
rustc = next(Path.home().glob(".rustup/toolchains/*/bin/rustc"))
output.parent.mkdir(parents=True, exist_ok=True)
command = [rustc, source, "--edition=2021", "--crate-name", "semio", "-C", "debuginfo=0",
           "-L", f"dependency={library.parent}", "--extern", f"semio_framework_repo_dashboard={library}", "-o", output]
subprocess.run(["/usr/bin/time", "-l", *command], check=True)

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

print(json.dumps({"binary":str(output),"sha256":sha(output),"library":str(library),
                  "librarySha256":sha(library),"entrypointSha256":sha(source)}))
