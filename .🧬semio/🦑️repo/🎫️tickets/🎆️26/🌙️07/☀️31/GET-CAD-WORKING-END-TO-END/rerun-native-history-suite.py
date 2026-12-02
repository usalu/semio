"""🧪️ Reuse the measured native History test binary under Cargo's configured test stack."""
import os
from pathlib import Path
import re
import subprocess
import tomllib

ticket = Path(__file__).resolve().parent
workspace = ticket.parents[6]
generated = ticket / "🗑️generated"
source = (generated / "link-cad-history-live-member-root.log").read_text(errors="replace")
assert "1 passed; 0 failed" in source
binary = Path(re.search(r"^\s*Running .*?\((/[^\n]*cad_editor_history_convergence-[a-f0-9]+)\)$", source, re.MULTILINE)[1])
assert binary.is_file()
manifest = workspace / "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust"
config = tomllib.loads((workspace / ".cargo" / "config.toml").read_text())
environment = {**os.environ, "RUST_MIN_STACK": config["env"]["RUST_MIN_STACK"]}
with (generated / "native-history-convergence-live-member-root-reuse-measured.log").open("x") as log:
    print(f"Native History candidate {binary.name}, {binary.stat().st_size} bytes, test thread stack {environment['RUST_MIN_STACK']}", file=log, flush=True)
    status = subprocess.run(
        [str(binary), "--test-threads=1", "--nocapture"],
        cwd=manifest, env=environment, stdout=log, stderr=subprocess.STDOUT,
    ).returncode
    print(f"Native full CAD History convergence exit {status}", file=log, flush=True)
raise SystemExit(status)
