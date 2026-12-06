"""🔧️ Run the source-stage faults and link the public CLI under one admitted Cargo owner."""
from pathlib import Path
import os
import subprocess
import sys

ticket=Path(__file__).resolve().parent
script=ticket/"verify-native.py"
for arguments in (
    ("fused-copy-workspace", "test", "--locked", "-p", "semio-framework-filesystem-workspace", "--lib", "copy_"),
    ("fused-copy-cli", "build", "--locked", "-p", "semio-framework-repo-cli", "--bin", "repo"),
):
    env=dict(os.environ)
    if arguments[1]=="test":
        env["SEMIO_TICKET_MANIFEST"]="🧰️framework/Cargo.toml"
    result=subprocess.run([sys.executable,script,*arguments],env=env).returncode
    if result:
        sys.exit(result)
