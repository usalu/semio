"""🔍 Observe pinned Cargo metadata's actual file effects in a finite workspace."""

import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
checkout = next(parent for parent in ticket.parents if (parent / ".cargo/config.toml").is_file())
cargo = Path(sys.argv[1]).resolve(strict=True)
rustc = cargo.with_name("rustc.exe" if os.name == "nt" else "rustc")
manifest = b"""[workspace]
[package]
name = "metadata_observation_probe"
version = "0.2.0"
edition = "2021"
build = "build.rs"
[lib]
path = "lib.rs"
[dependencies]
fixture_absent = { git = "https://example.invalid/fixture.git" }
"""
lock = b'version = 4\n\n[[package]]\nname = "metadata_observation_probe"\nversion = "0.1.0"\n'
def roster(root):
    return {path.relative_to(root).as_posix():hashlib.sha256(path.read_bytes()).hexdigest()
            for path in root.rglob("*") if path.is_file()}

with tempfile.TemporaryDirectory(prefix="ci-", dir=generated) as scratch:
    private = Path(scratch)
    workspace = private / "workspace"
    workspace.mkdir()
    (workspace / "Cargo.toml").write_bytes(manifest)
    (workspace / "lib.rs").write_text("pub fn evidence() {}\n")
    (workspace / "build.rs").write_text('fn main(){std::fs::write("unexpected-build", "executed").unwrap();}\n')
    home = private / "cargo"
    home.mkdir()
    environment = {key:value for key,value in os.environ.items()
                   if not key.startswith(("CARGO_", "RUST", "RUSTUP_"))}
    environment.update(CARGO_HOME=str(home), CARGO_NET_OFFLINE="true", RUSTC=str(rustc),
                       RUSTC_WRAPPER="", RUSTC_WORKSPACE_WRAPPER="")
    for label, locked in (("absent", None), ("stale", lock), ("without-compiler", lock)):
        if locked is not None:
            (workspace / "Cargo.lock").write_bytes(locked)
        before = roster(workspace)
        before_home = roster(home)
        argv = [cargo, "metadata", "--offline", "--locked", "--no-deps", "--format-version", "1",
                "--manifest-path", "Cargo.toml"]
        actual_env = environment
        if label == "without-compiler":
            target, build = private / "target", private / "build"
            actual_env = dict(environment, RUSTC=str(private / "no-such-compiler"), CARGO_TARGET_DIR=str(target),
                              CARGO_BUILD_BUILD_DIR=str(build))
            argv += ["--config", str(checkout / ".cargo/config.toml"), "--config", "build.build-dir=" + json.dumps(str(build),ensure_ascii=False)]
        result = subprocess.run(argv, cwd=workspace, env=actual_env, capture_output=True, timeout=30)
        assert result.returncode == 0, (label, result.stderr)
        output = json.loads(result.stdout)
        assert output["packages"][0]["version"] == "0.2.0", output
        assert output["resolve"] is None, output
        if label == "without-compiler":
            assert Path(output["target_directory"]) == target, output
            assert Path(output["build_directory"]) == build, output
            assert not target.exists() and not build.exists()
        after_home = roster(home)
        assert roster(workspace) == before
        print(json.dumps({"lock":label,"workspaceWrites":[],
                          "cargoHomeWrites":sorted(name for name, value in after_home.items() if before_home.get(name) != value),
                          "targets":[target["kind"] for target in output["packages"][0]["targets"]],
                          "stdoutSha256":hashlib.sha256(result.stdout).hexdigest()}))
