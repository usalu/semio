"""🧪 Exercise both current Rust domains under their owning Cargo workspace."""
import os
import subprocess
import sys
from pathlib import Path

ticket = Path(__file__).resolve().parent
for label, package, manifest, features in [
    ("pins", "semio-framework-tool-registry", "Cargo.toml", ["--features=resolve"]),
    ("records", "semio-framework-filesystem-workspace", "🧰️framework/Cargo.toml", []),
]:
    subprocess.run([sys.executable, ticket / "verify-native.py", "final-held-" + label, "test", "--locked",
                    "-p", package, "--lib", *features], env=dict(os.environ, SEMIO_TICKET_MANIFEST=manifest), check=True)
