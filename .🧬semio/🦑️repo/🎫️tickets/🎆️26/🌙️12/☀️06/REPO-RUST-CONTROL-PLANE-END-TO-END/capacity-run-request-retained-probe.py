"""🧪 Compiles the authored native run-request fixture against one retained compiler capsule."""

from hashlib import file_digest, sha256
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib

workspace = Path.cwd()
ticket = Path(__file__).resolve().parent
source = workspace / "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧭️run"
crate_dir = source / "📦️packages" / "🦀️rust"
manifest = tomllib.loads((crate_dir / "Cargo.toml").read_text())
crate = manifest["package"]["name"].replace("-", "_")
capsule, rustc, sdk = (Path(arg).resolve(strict=True) for arg in sys.argv[1:4])
expected_receipt = sys.argv[4]
local_dependencies = sys.argv[5:] == ["--compile-local-dependencies"]
assert local_dependencies or not sys.argv[5:], "unrecognized probe arguments"
receipt = (capsule / "evidence.json").read_bytes()
assert sha256(receipt).hexdigest() == expected_receipt, "retained archive receipt changed"
evidence = json.loads(receipt)
archive = capsule / "files"

def digest(path):
    assert path.is_file() and not path.is_symlink(), path
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()

direct = []
missing = []
absent = set()
retained = {}
for name in manifest["dependencies"]:
    alias = name.replace("-", "_")
    matches = sorted(archive.glob(f"lib{alias}-*.rlib"))
    if len(matches) != 1:
        missing.append(f"{name}: expected one retained rlib, found {len(matches)}")
        if not matches:
            absent.add(alias)
        continue
    artifact, = matches
    companions = (artifact, artifact.with_suffix(".rmeta"), artifact.with_suffix(".rmeta.semio-deps"))
    for dependency in companions:
        assert digest(dependency) == evidence["files"].get(dependency.name), dependency
    retained[alias] = artifact
    direct.extend(f"--extern={alias}={path}" for path in (artifact.with_suffix(".rmeta"), artifact))

print(json.dumps({"archiveProducer": evidence["producer"], "archiveSource": evidence["sourceDigest"],
                  "expectedDependencies": list(manifest["dependencies"]), "blockers": missing}), flush=True)
allowed = {"semio_framework_capacity_schema", "semio_framework_toml_syntax"}
if missing and not (local_dependencies and absent == allowed and len(missing) == len(allowed)):
    raise SystemExit(66)

unproven = {path.name for path in archive.iterdir()} - set(evidence["files"]) - {".semio-artifact.json"}
assert not unproven, ("unproven transitive archives", sorted(unproven))
for name, checksum in evidence["files"].items():
    assert Path(name).name == name and digest(archive / name) == checksum, name

target_lib = Path(subprocess.check_output([rustc, "--print", "target-libdir"], text=True).strip()).resolve(strict=True)
assert target_lib == Path(evidence["toolchain"]).resolve(strict=True), "retained compiler and rustc differ"
linker = (target_lib.parent / "bin/rust-lld").resolve(strict=True)
source_files = [source / path for path in ("🦀️.rs", "policy.rs", "🧬️schema/🔣️.json",
                                           "🧪️tests/🦀️.rs", "🧪️tests/class-flags.json")]
if missing:
    schema_crate = source.joinpath("../../🧬️schema/📦️packages/🦀️rust").resolve(strict=True)
    toml_crate = workspace / "🧰️framework/🔨️modules/📚️compiler/📖️syntax/📋️toml/📦️packages/🦀️rust"
    schema_config = tomllib.loads((schema_crate / "Cargo.toml").read_text())
    toml_config = tomllib.loads((toml_crate / "Cargo.toml").read_text())
    shared = tomllib.loads((workspace / "Cargo.toml").read_text())["workspace"]["package"]
    assert manifest["dependencies"]["semio-framework-capacity-schema"]["features"] == ["validation"]
    assert schema_config["features"]["validation"] == ["dep:semio-framework-schema-validator"]
    assert schema_config["dependencies"] == {
        "semio-framework-schema-validator": {"workspace": True, "optional": True},
        "serde_json": {"workspace": True},
    }
    assert schema_config["build-dependencies"] == {"serde_json": {"workspace": True}}
    # Generate the same schema inputs that the authored Cargo build uses.
    assert "target" not in schema_config and "target" not in toml_config
    assert not toml_config.get("dependencies") and not toml_config.get("build-dependencies")
    assert "build" not in toml_config["package"] and not toml_config.get("features")
    assert schema_config["package"]["edition"] == {"workspace": True} and shared["edition"] == "2021"
    assert toml_config["package"]["edition"] == "2024"
    schema_generator = (schema_crate / schema_config["package"]["build"]).resolve()
    schema_source = (schema_crate / schema_config["lib"]["path"]).resolve()
    toml_source = (toml_crate / toml_config["lib"]["path"]).resolve()
    source_files.extend([schema_generator, schema_source, toml_source, schema_source.parent / "🔣️.json",
                         schema_crate / "Cargo.toml", toml_crate / "Cargo.toml", crate_dir / "Cargo.toml", workspace / "Cargo.toml"])
original = {file: digest(file) for file in source_files}
environment = {key: value for key, value in os.environ.items()
               if key not in {"RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTDOCFLAGS", "CARGO_BUILD_TARGET"}}
environment.update(SDKROOT=str(sdk), CARGO_MANIFEST_DIR=str(crate_dir), CARGO_NET_OFFLINE="true")
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="cap-request-", dir=generated) as scratch:
    scratch = Path(scratch)
    executable = scratch / "test"
    compile_args = [rustc, "-Cdebuginfo=0", "-Zunstable-options", "-Clinker-flavor=darwin-lld",
                    f"-Clinker={linker}", f"-Ldependency={archive}", f"-Ldependency={scratch}"]
    def compile(arguments, env=environment):
        subprocess.run([*compile_args, *arguments], env=env, timeout=90, check=True)

    if missing:
        def link_retained(name):
            library = retained[name]
            return [f"--extern={name}={path}" for path in (library.with_suffix(".rmeta"), library)]
        serde = link_retained("serde_json")
        validator = link_retained("semio_framework_schema_validator")
        generator = scratch / "generate"
        out = scratch / "schema"
        out.mkdir()
        schema_environment = {**environment, "CARGO_MANIFEST_DIR": str(schema_crate), "OUT_DIR": str(out)}
        compile(["--edition=2021", "--crate-name", "capacity_schema_generator", *serde, schema_generator, "-o", generator], schema_environment)
        subprocess.run([generator], env=schema_environment, timeout=15, check=True)
        for dependency, edition, authored, flags in (
            ("semio_framework_capacity_schema", "2021", schema_source, [*serde, *validator, "--cfg", 'feature="validation"']),
            ("semio_framework_toml_syntax", "2024", toml_source, []),
        ):
            output = scratch / f"lib{dependency}.rlib"
            compile([f"--edition={edition}", "--crate-type=rlib", "--crate-name", dependency, *flags, authored, "-o", output],
                    schema_environment if dependency.endswith("capacity_schema") else environment)
            direct.extend(["--extern", f"{dependency}={output}"])
    compile(["--edition=2021", "--crate-name", crate, "--test", *direct, source / "🦀️.rs", "-o", executable])
    subprocess.run([executable, "tests::class_and_pausable_flags_equal_the_shared_vectors",
                    "--exact", "--test-threads=1"], env=environment, timeout=15, check=True)
assert {file: digest(file) for file in source_files} == original, "request sources changed during probe"
