"""🔒 Check and refresh Puzzle workspace lockfiles against the cached dependency graph."""

import argparse
import difflib
import json
import os
from pathlib import Path
import subprocess
import sys
import tomllib

root = Path.cwd()
output = Path(__file__).resolve().parent / "🗑️generated" / "locks"
toolchains = root / ".cache/b/t/m/r"
compiler = "rustc.exe" if os.name == "nt" else "rustc"
rustc = os.getenv("RUSTC") or next(toolchains.glob(f"*/toolchains/nightly-2026-07-20-*/bin/{compiler}"))
env = {
    **os.environ,
    "CARGO_HOME": str(root / ".cache/b/r/m/cargo/home"),
    "RUSTC": str(rustc),
    "RUSTC_WRAPPER": "",
}
plugin = root / "✏️s/🔌️plugins/🧩️puzzle"
artifacts = plugin / "🗿️artifacts"
workspaces = {
    "plugin": plugin,
    "bridge": plugin / "🏭️bridge",
    "2d": artifacts / "◻️2d",
    "3d": artifacts / "🧊️3d",
    "5d": artifacts / "🖐️5d",
    "hub": root / "🌎️hub",
}

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("workspaces", nargs="*", metavar="workspace")
parser.add_argument("--apply", action="store_true")
args = parser.parse_args()

def external_packages(lock):
    return [package for package in tomllib.loads(lock)["package"] if "source" in package]

failed = False
for label in args.workspaces or workspaces:
    workspace = workspaces[label]
    log = output / label
    log.mkdir(parents=True, exist_ok=True)
    original = workspace / "Cargo.lock"
    before = original.read_text()
    cargo = ["repo", "tools", "exec", "--light", f"--cwd={workspace}", "cargo", "--"]
    update = ["update", "--workspace", "--offline"]
    preview = subprocess.run([*cargo, *update, "--dry-run"], env=env, capture_output=True)
    (log / "preview.log").write_bytes(preview.stderr)
    print(label, preview.returncode, preview.stderr.decode(errors="replace")[-1200:], flush=True)
    if preview.returncode or original.read_text() != before:
        failed = True
        print(label, "preview failed or the live lock changed during preview", flush=True)
        continue
    if not args.apply:
        continue

    updated = subprocess.run([*cargo, *update], env=env, capture_output=True)
    (log / "update.log").write_bytes(updated.stderr)
    if updated.returncode:
        failed = True
        print(label, updated.returncode, updated.stderr.decode(errors="replace")[-1200:], flush=True)
        continue
    after = original.read_text()
    changes = "".join(difflib.unified_diff(before.splitlines(True), after.splitlines(True)))
    (log / "changes.diff").write_text(changes)
    same = external_packages(before) == external_packages(after)
    failed |= not same
    print(label, "external packages identical:", same, flush=True)
    print(changes or "No changes", flush=True)
    verified = subprocess.run(
        [*cargo, "metadata", "--offline", "--locked", "--format-version", "1"],
        env=env, capture_output=True,
    )
    (log / "metadata.log").write_bytes(verified.stderr)
    if verified.returncode:
        failed = True
        print(label, verified.returncode, verified.stderr.decode(errors="replace")[-1200:], flush=True)
        continue
    metadata = json.loads(verified.stdout)
    print(label, len(metadata["workspace_members"]), "workspace members", flush=True)
sys.exit(failed)
