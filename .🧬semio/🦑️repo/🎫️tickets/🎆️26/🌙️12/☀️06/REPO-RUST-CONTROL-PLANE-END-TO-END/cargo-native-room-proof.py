"""Run Cargo lane room fixtures against source-linked Rust and retained dependencies."""
from hashlib import file_digest
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib

ticket = Path(__file__).resolve().parent
repo = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
compiler, sdk, capsule = [Path(argument).resolve(strict=True) for argument in sys.argv[1:4]]
modules = repo / "🧰️framework/🔨️modules"
lanes = Path(sys.argv[4]).resolve(strict=True)
libraries = (
    (modules / "⚙️runtime/🗣️language", ("serde_json",)),
    (modules / "🏃️process/🔖️identity", ("serde_json",)),
    (lanes.parent / "⏱️ledger", ("serde", "serde_json", "semio_framework_hash")),
    (lanes, ("serde", "serde_json", "semio_framework_hash", "semio_framework_runtime_language",
             "semio_framework_process_identity", "semio_framework_repo_cargo_ledger")),
)
edition = tomllib.loads((repo / "Cargo.toml").read_text())["workspace"]["package"]["edition"]
metadata = json.loads((capsule / "evidence.json").read_bytes())["files"]
files = capsule / "files"
for name, digest in metadata.items():
    path = files / name
    assert path.is_file() and not path.is_symlink(), path
    with path.open("rb") as stream:
        assert file_digest(stream, "sha256").hexdigest() == digest, path

def package(directory):
    manifest = directory / "📦️packages/🦀️rust/Cargo.toml"
    content = tomllib.loads(manifest.read_text())
    name = content["package"]["name"].replace("-", "_")
    package_edition = content["package"]["edition"]
    return name, edition if package_edition == {"workspace": True} else package_edition, manifest.parent / content["lib"]["path"]

links = {}
for name in ("serde", "serde_json", "semio_framework_hash"):
    archive, = files.glob(f"lib{name}-*.rlib")
    links[name] = [f"--extern={name}={path}" for path in (archive.with_suffix(".rmeta"), archive)]

with tempfile.TemporaryDirectory(prefix="s-", dir=ticket / "🗑️generated") as temporary:
    work = Path(temporary)
    env = dict(os.environ, SDKROOT=str(sdk), TMPDIR=temporary, TMP=temporary, TEMP=temporary,
               SEMIO_STAGE_TEST_ROOT=temporary, SEMIO_STAGE_TEST_CARGO=str(compiler.with_name("cargo")),
               SEMIO_TEST_ARTIFACT_DIR=temporary)
    target = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
    linker = target.parent / "bin/rust-lld"
    flags = [compiler, f"-Ldependency={files}", f"-Ldependency={work}",
             "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}"]
    for directory, dependencies in libraries:
        name, language, source = package(directory)
        output = work / f"lib{name}.rlib"
        subprocess.run([*flags, f"--edition={language}", f"--crate-name={name}", "--crate-type=rlib",
                        *[flag for dependency in dependencies for flag in links[dependency]], source, "-o", output],
                       cwd=repo, env=env, check=True, timeout=60)
        links[name] = [f"--extern={name}={output}"]
    program = work / "room"
    names = ("serde_json", "semio_framework_repo_cargo_lanes")
    subprocess.run([*flags, "--edition=2021", *[flag for name in names for flag in links[name]],
                    ticket / "cargo-native-room-proof.rs", "-o", program],
                   cwd=repo, env=env, check=True, timeout=60)
    fixture = lanes / "🧪️tests/🧫️fixtures/💽️host-room.json"
    subprocess.run([program, fixture], cwd=repo, env=env, check=True, timeout=30)
