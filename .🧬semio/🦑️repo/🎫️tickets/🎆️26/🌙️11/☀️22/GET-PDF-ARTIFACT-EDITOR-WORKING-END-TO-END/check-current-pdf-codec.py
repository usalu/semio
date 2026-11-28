"""🔐 Verify the current PDF security reader and all four writer algorithms through the repository tool."""

from pathlib import Path
import subprocess

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
workspace = next((root / "✏️s").glob("*plugins/*stdio/*artifacts/*pdf/Cargo.toml"))
packages = ["semio-s-artifact-stdio-pdf-inferences", "semio-s-artifact-stdio-pdf-io-export"]
command = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--", "test", "--manifest-path", str(workspace), "--lib"]
for package in packages:
    command.extend(["-p", package])
subprocess.run(command, cwd=root, check=True)
