"""🧪 Exercise actual Cargo path dependency and build script invalidation between immutable roots."""

from hashlib import file_digest, sha256
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

import sys

sys.dont_write_bytecode = True
from cross_target_cache import prepare_cross_target


ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
cargo = toolchain / "bin/cargo"
target = "aarch64-unknown-linux-musl"
name = "cut-qualification-probe"
environment = dict(os.environ, CARGO_HOME=str(generated / "cargo-home"), RUSTC=str(toolchain / "bin/rustc"),
                   RUSTC_WRAPPER="", RUSTC_WORKSPACE_WRAPPER="",
                   CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=str(generated / "linux-lease-cc"),
                   CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUSTFLAGS=f"-Clink-arg=-fuse-ld={toolchain}/lib/rustlib/aarch64-apple-darwin/bin/gcc-ld/ld.lld")
for key in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS"):
    environment.pop(key, None)


def command(env, *args):
    return subprocess.run([cargo, *args], cwd="/private/tmp", env=env, stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT, text=True, timeout=90)


def prepare(cut, marker, leaf="cut-qualification-leaf"):
    (cut / "src").mkdir(parents=True)
    (cut / "leaf/src").mkdir(parents=True)
    manifest = cut / "Cargo.toml"
    manifest.write_text(f'''[package]
name = "cut-qualification-probe"
version = "0.1.0"
edition = "2021"
[dependencies]
probe-leaf = {{ package = "{leaf}", path = "leaf" }}
itoa = "=1.0.18"
[workspace]
exclude = ["leaf"]
''')
    (cut / "leaf/Cargo.toml").write_text(f'''[package]
name = "{leaf}"
version = "0.1.0"
edition = "2021"
[workspace]
''')
    (cut / "leaf/src/lib.rs").write_text(f'pub fn {marker}_export() -> &\'static str {{ "{marker}-source-export" }}\n')
    (cut / "marker").write_text(f"host-{marker}-marker")
    (cut / "build.rs").write_text('''fn main() {
    println!("cargo:rerun-if-changed=marker");
    println!("cargo:rustc-env=CUT_MARKER={}", std::fs::read_to_string("marker").unwrap());
}
''')
    (cut / "src/main.rs").write_text('fn main() { println!("{} {} {}", env!("CUT_MARKER"), '
                                    'probe_leaf::' + marker + '_export(), '
                                    'itoa::Buffer::new().format(std::process::id())); }\n')
    result = command(environment, "generate-lockfile", "--offline", "--manifest-path", manifest)
    assert result.returncode == 0, result.stdout
    return manifest


def build(env, manifest):
    return command(env, "build", "--manifest-path", manifest, "--target", target, "--release", "--frozen", "--jobs", "1", "-v")


def identity(file):
    facts = file.stat()
    with file.open("rb") as stream:
        return (facts.st_ino, facts.st_mtime_ns, file_digest(stream, "sha256").hexdigest())


def observe(env, marker):
    state = Path(env["CARGO_TARGET_DIR"]) / target / "release"
    executable = state / name
    payload = executable.read_bytes()
    assert payload[:7] == b"\x7fELF\x02\x01\x01" and int.from_bytes(payload[18:20], "little") == 183
    assert f"host-{marker}-marker".encode() in payload and f"{marker}-source-export".encode() in payload
    (registry,) = (state / "deps").glob("libitoa-*.rlib")
    return identity(registry)


with tempfile.TemporaryDirectory(prefix="cut-cache-", dir=generated) as scratch:
    root = Path(scratch)
    alpha, beta = (prepare(root / marker, marker) for marker in ("alpha", "beta"))
    renamed = prepare(root / "renamed", "renamed", "cut-qualification-renamed")
    again = prepare(root / "again", "again")
    sysroot = root / "sysroot"
    sysroot.mkdir()
    header = sysroot / "header.h"
    header.write_text("#define FIXTURE_NATIVE_ROOT 1\n")
    legacy = {**environment, "CARGO_TARGET_DIR": str(root / "legacy")}
    result = build(legacy, alpha)
    assert result.returncode == 0, result.stdout
    os.utime(beta.parent / "src/main.rs", None)
    rejected = build(legacy, beta)
    assert rejected.returncode == 101 and "Fresh cut-qualification-leaf" in rejected.stdout and "E0425" in rejected.stdout, rejected.stdout
    print("unchecked transition reproduced stale Rust path dependency", flush=True)
    class BeforeCargo(Exception):
        pass

    def prepared(manifest, env=environment, namespace="qualified"):
        cut = manifest.parent
        source = sha256(cut.name.encode()).hexdigest()
        return prepare_cross_target(cargo, manifest, cut, source, target, root / namespace, env,
                                    "/private/tmp", binary=name, native_materials=(sysroot,))

    impossible = str(1 + shutil.disk_usage(root).total // 2**20)
    refused = {**environment, "SEMIO_QUALIFICATION_MIN_FREE_MIB": impossible}
    try:
        with prepared(alpha, refused, "disk"):
            raise AssertionError("Low disk still opened the compiler body")
    except SystemExit as error:
        assert str(error) == "Physical disk has insufficient space for cross compilation"
    with prepared(alpha, {**environment, "SEMIO_QUALIFICATION_MIN_FREE_MIB": "1"}, "disk"):
        print("physical disk guard refused an unfit compiler and admitted a fitting one", flush=True)

    for manifest in (alpha, beta, renamed, again, again):
        cut = manifest.parent
        if manifest == beta:
            try:
                with prepared(beta):
                    raise BeforeCargo
            except BeforeCargo:
                pass
        with prepared(manifest) as env:
            if manifest == alpha:
                try:
                    with prepared(alpha):
                        raise AssertionError("An overlapping owner entered the same cache namespace")
                except BlockingIOError:
                    pass
            result = build(env, manifest)
            assert result.returncode == 0, result.stdout
            identical_registry = observe(env, cut.name)
            if cut.name == "alpha":
                assert "Compiling itoa v1.0.18" in result.stdout, result.stdout
                original_registry = identical_registry
            else:
                assert "Fresh itoa v1.0.18" in result.stdout and identical_registry == original_registry, result.stdout
    assert "Fresh cut-qualification-leaf" in result.stdout, result.stdout
    qualified_path = Path(env["CARGO_TARGET_DIR"])

    def component_path(target_path):
        return target_path.with_name(target_path.name + ".components.json")

    def read_components(target_path):
        receipt = json.loads(component_path(target_path).read_bytes())
        assert receipt["registryKey"].startswith(target_path.name)
        return receipt["components"]

    baseline = read_components(qualified_path)
    component_path(qualified_path).write_bytes(b"corrupted previous diagnostics")
    with prepared(again) as same:
        assert Path(same["CARGO_TARGET_DIR"]) == qualified_path
        assert read_components(qualified_path) == baseline
    colliding = prepare(root / "colliding", "colliding", "itoa")
    with prepared(colliding) as separate:
        separate_path = Path(separate["CARGO_TARGET_DIR"])
        assert separate_path != qualified_path
        assert read_components(separate_path)["sourceIsolation"] is not None
        result = build(separate, colliding)
        assert result.returncode == 0, result.stdout
        matching = tuple((separate_path / target / "release/deps").glob("libitoa-*.rlib"))
        assert len(matching) == 2, matching
        clean = command(separate, "clean", "--manifest-path", colliding, "--target-dir", separate_path, "--target", target,
                        "--release", "--frozen", "--package", "itoa@0.1.0")
        assert clean.returncode == 0 and not any(path.exists() for path in matching), clean.stdout
        assert observe(same, "again") == original_registry
        print("Cargo ignores version during package retirement; a same-name path package is source-isolated", flush=True)
    flags = "CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUSTFLAGS"
    with prepared(again, {**environment, flags: environment[flags] + " -Clink-arg=-Wl,--build-id=none"}) as altered:
        altered_path = Path(altered["CARGO_TARGET_DIR"])
        assert altered_path != qualified_path
        changed = read_components(altered_path)
        assert {k for k in baseline if baseline[k] != changed[k]} == {"settings", "settingDigests"}
        assert {k for k in baseline["settingDigests"] if baseline["settingDigests"][k] != changed["settingDigests"][k]} == {flags}
        assert str(sysroot).encode() not in component_path(altered_path).read_bytes()
        assert environment[flags].encode() not in component_path(altered_path).read_bytes()
    header.write_text("#define FIXTURE_NATIVE_ROOT 2\n")
    with prepared(again) as altered:
        altered_path = Path(altered["CARGO_TARGET_DIR"])
        assert altered_path != qualified_path
        changed = read_components(altered_path)
        assert {k for k in baseline if baseline[k] != changed[k]} == {"materials", "materialDigests"}
        material = sha256(json.dumps(str(sysroot.resolve()), ensure_ascii=True).encode()).hexdigest()
        assert {k for k in baseline["materialDigests"] if baseline["materialDigests"][k] != changed["materialDigests"][k]} == {material}
    graph = command(environment, "-Z", "unstable-options", "build", "--unit-graph", "--manifest-path", again,
                    "--bin", name, "--target", target, "--release", "--frozen")
    assert graph.returncode == 0, graph.stdout
    packages = {unit["pkg_id"] for unit in json.loads(graph.stdout)["units"] if unit["pkg_id"].startswith("path+file:")}
    source = sha256(again.parent.name.encode()).hexdigest()
    with prepare_cross_target(cargo,again,again.parent,source,target,qualified_path.parent,environment,
                              "/private/tmp",binary=name,native_materials=(sysroot,),
                              retire=(qualified_path.name,source,packages)):
        profile = qualified_path/target/"release"
        assert not (profile/name).exists()
        (registry,) = (profile/"deps").glob("libitoa-*.rlib")
        assert identity(registry) == original_registry
    print("retired same-Source first-party compiler outputs while preserving the original registry file", flush=True)
    print("verified old/new/renamed/reintroduced ARM64 payloads, host build script, overlap refusal, aborted build recovery, unchanged registry artifact, same-cut reuse, distinct flag/sysroot namespaces and private component receipt replacement", flush=True)
