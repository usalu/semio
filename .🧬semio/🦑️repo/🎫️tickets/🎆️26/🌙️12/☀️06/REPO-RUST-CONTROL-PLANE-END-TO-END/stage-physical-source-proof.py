"""Verify the live Stage owner with authenticated Rust inputs and isolated offline Cargo."""

from hashlib import file_digest, sha256
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
compiler, sdk = (Path(arg).resolve(strict=True) for arg in sys.argv[1:3])
assert len(sys.argv) == 3, "Usage: stage-physical-source-proof.py <pinned rustc> <macOS SDK>"
assert sdk.name == "MacOSX26.5.sdk", sdk
capsule = generated / "ia-U7YPEZ"
evidence_bytes = (capsule / "evidence.json").read_bytes()
assert sha256(evidence_bytes).hexdigest() == "94b002b893f3cf172c52b399a25fb7f73ae786dd658d411722c07fccffe3a8be"
evidence = json.loads(evidence_bytes)
archives = capsule / "files"
assert archives.is_dir() and not archives.is_symlink()
assert {path.name for path in archives.iterdir()} == set(evidence["files"])
for name, expected in evidence["files"].items():
    artifact = archives / name
    assert artifact.is_file() and not artifact.is_symlink(), artifact
    with artifact.open("rb") as stream:
        assert file_digest(stream, "sha256").hexdigest() == expected, artifact

target_lib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True, timeout=15).strip())
assert target_lib.resolve(strict=True) == Path(evidence["toolchain"]).resolve(strict=True)
assert compiler == (target_lib.parents[3] / "bin/rustc").resolve(strict=True)
cargo = compiler.with_name("cargo").resolve(strict=True)
linker = (target_lib.parent / "bin/rust-lld").resolve(strict=True)
base = [compiler, f"-Ldependency={archives}", "-Zunstable-options",
        "-Clinker-flavor=darwin-lld", f"-Clinker={linker}"]

framework = Path("🧰️framework/🔨️modules").resolve(strict=True)
repo = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules").resolve(strict=True)
stage = repo / "📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock"
stage_sources = [stage / name for name in (
    "🦀️.rs", "ingress.rs", "command.rs", "🧪️tests/command.rs",
    "🧪️tests/ingress.json", "🧪️tests/compiler.json", "🧪️tests/compiler-source.json",
)] + [stage.parent / "🧬️schema/🔣️.json"]
observed = {path: sha256(path.read_bytes()).hexdigest() for path in stage_sources}

def retained(crate):
    artifact, = archives.glob(f"lib{crate}-*.rlib")
    return f"--extern={crate}={artifact}"

hash_library = retained("semio_framework_hash")
dependencies = [
    ("semio_framework_physical_lock", framework / "🏃️process/🔒️leases/📁️physical/🦀️.rs", "2021", []),
    ("semio_framework_toml_syntax", framework / "📚️compiler/📖️syntax/📋️toml/🦀️.rs", "2024", []),
    ("semio_framework_filesystem_workspace", framework / "📁️filesystem/📝️workspace/🦀️.rs", "2021", [hash_library]),
]
remove = {"RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTDOCFLAGS", "CARGO_BUILD_TARGET"}
environment = {key: value for key, value in os.environ.items() if key not in remove}
environment.update(SDKROOT=str(sdk), CARGO_NET_OFFLINE="true", CARGO_BUILD_JOBS="1")

with tempfile.TemporaryDirectory(prefix="s", dir=generated) as temporary:
    scratch = Path(temporary)
    environment.update(TMPDIR=temporary, TMP=temporary, TEMP=temporary,
                       SEMIO_STAGE_TEST_ROOT=temporary, SEMIO_STAGE_TEST_CARGO=str(cargo),
                       SEMIO_TEST_ARTIFACT_DIR=temporary)
    direct = [hash_library, retained("serde"), retained("serde_json")]
    for crate, source, edition, externs in dependencies:
        library = scratch / f"lib{crate}.rlib"
        subprocess.run([*base, f"--edition={edition}", "--crate-type=rlib", f"--crate-name={crate}",
                        *externs, source, "-o", library], env=environment, timeout=45, check=True)
        direct.append(f"--extern={crate}={library}")
    test = scratch / "stage"
    subprocess.run([*base, f"-Ldependency={scratch}", "--edition=2021", "--test",
                    "--crate-name=semio_framework_repo_stage_lock", *direct, stage / "🦀️.rs",
                    "-o", test], env=environment, timeout=60, check=True)
    subprocess.run([test, "--include-ignored", "--test-threads=1"], env=environment, timeout=90, check=True)

assert {path: sha256(path.read_bytes()).hexdigest() for path in stage_sources} == observed, "Stage source changed during this proof"
print(json.dumps({"archiveProducer": evidence["producer"], "archiveSource": evidence["sourceDigest"],
                  "stageSources": {str(path.relative_to(stage.parent)): digest for path, digest in observed.items()}}))
