"""⌨️ Build the terminal driver against the same Rust libraries as the dashboard."""
from pathlib import Path
import subprocess
import shutil
import tomllib

ticket=Path(__file__).resolve().parent
workspace=next(root for root in ticket.parents if (root/"rust-toolchain.toml").is_file())
generated=ticket/"🗑️generated"
deps=generated/"entry/debug/deps"
channel=tomllib.loads((workspace/"rust-toolchain.toml").read_text())["toolchain"]["channel"]
rustup=shutil.which("rustup")
if not rustup:raise RuntimeError("Pinned compiler manager required")
compiler=subprocess.check_output([rustup,"which","--toolchain",channel,"rustc"],text=True).strip()
args=[compiler,"--edition=2021","-A","dead_code","-L","dependency="+str(deps)]
for crate in ("portable_pty","vt100","serde_json"):
    lib=max(deps.glob("lib"+crate+"-*.rlib"),key=lambda path:path.stat().st_mtime)
    args+=["--extern",crate+"="+str(lib)]
destination=generated/"dashboard-tracked-task-pty-v2"
temporary=destination.with_suffix(".building")
subprocess.run(args+[str(ticket/"dashboard-real-task-pty.rs"),"-o",str(temporary)],check=True)
temporary.replace(destination)
