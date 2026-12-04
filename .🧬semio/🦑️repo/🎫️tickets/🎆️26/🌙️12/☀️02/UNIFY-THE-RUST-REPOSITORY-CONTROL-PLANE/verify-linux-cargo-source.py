"""🧪 Run pinned Cargo dependency resolution against the private sealed Linux source."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

source = Path(sys.argv[1]).resolve(strict=True)
assert source.parent == Path("/Volumes/semio-input-proof")
generated = Path(__file__).parent / "🗑️generated"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
env = dict(os.environ, RUSTC=str(toolchain / "rustc"), CARGO_HOME=str(generated / "cargo-home"),
           RUSTC_WRAPPER="", RUSTC_WORKSPACE_WRAPPER="")
manifest = source / "Cargo.toml"
lock = source / "Cargo.lock"
before = hashlib.sha256(lock.read_bytes()).hexdigest()
update = [toolchain / "cargo", "update", "--workspace", "--dry-run", "--offline", "--manifest-path", manifest]
subprocess.run(update, cwd=source, env=env, check=True, timeout=180)
metadata = subprocess.run([toolchain / "cargo", "metadata", "--offline", "--locked", "--format-version=1",
                           "--no-deps", "--manifest-path", manifest], cwd=source, env=env,
                          capture_output=True, check=True, timeout=180)
packages = json.loads(metadata.stdout)["packages"]
by_name = {row["name"]: row for row in packages}
assert Path(by_name["semio-framework-repo-cli"]["manifest_path"]).is_file()
dependency_owner = Path(by_name["semio-os-store-member-open-store"]["manifest_path"]).parent
dependency = next(row for row in by_name["semio-os-store-member-open-store"]["dependencies"]
                  if row["name"] == "semio-s-artifact-draw-drawing-model")
drawing = (dependency_owner / dependency["path"]).resolve() / "Cargo.toml"
assert drawing.is_relative_to(source) and drawing.is_file()
assert hashlib.sha256(lock.read_bytes()).hexdigest() == before
print(json.dumps({"workspacePackages": len(packages), "unchangedLockSha256": before}))
