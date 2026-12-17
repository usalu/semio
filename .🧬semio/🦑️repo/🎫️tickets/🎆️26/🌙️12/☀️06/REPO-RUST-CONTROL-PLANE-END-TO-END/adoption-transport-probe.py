import os, subprocess, tomllib
from pathlib import Path

root = Path.cwd()
here = Path(__file__).resolve().parent
scratch = here / "🗑️generated/adoption-smoke"
scratch.mkdir(parents=True, exist_ok=True)
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
rustc = [str(toolchain / "bin/rustc"), "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}"]
env = {**os.environ, "SDKROOT": "/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk"}
lock = tomllib.loads((root / "Cargo.lock").read_text())["package"]
registry = Path.home() / ".cargo/registry/src"
archives = {}

def externs(names):
    return [arg for name in names for arg in ("--extern", f"{name}={archives[name]}")]

def library(name, features=(), depends=(), parent=None):
    records = [row for row in lock if row["name"] == name]
    pinned = next((row.split()[-1] for row in (parent or {}).get("dependencies", []) if row.startswith(name + " ")), None)
    if pinned: records = [row for row in records if row["version"] == pinned]
    assert len(records) == 1, (name, records)
    package = records[0]
    directory, = registry.glob("*/" + name + "-" + package["version"])
    manifest = tomllib.loads((directory / "Cargo.toml").read_text())
    output = scratch / name
    output.mkdir(exist_ok=True)
    package_env = {**env, "OUT_DIR": str(output), "CARGO_PKG_VERSION": package["version"], "CARGO_PKG_VERSION_PATCH": package["version"].split(".")[2], "CARGO_MANIFEST_DIR": str(directory), "RUSTC": rustc[0], "HOST": "aarch64-apple-darwin", "TARGET": "aarch64-apple-darwin", "CARGO_CFG_TARGET_ARCH": "aarch64", "CARGO_CFG_TARGET_POINTER_WIDTH": "64"}
    for feature in features: package_env["CARGO_FEATURE_" + feature.upper()] = "1"
    edition = "--edition=" + manifest["package"]["edition"]
    cfg = [arg for feature in features for arg in ("--cfg", f'feature="{feature}"')]
    if (directory / "build.rs").is_file():
        binary = output / "build"
        subprocess.run([*rustc, edition, str(directory / "build.rs"), "-o", str(binary)], env=package_env, check=True)
        built = subprocess.run([str(binary)], env=package_env, cwd=directory, text=True, capture_output=True, check=True)
        for line in built.stdout.splitlines():
            if line.startswith(("cargo:rustc-cfg=", "cargo::rustc-cfg=")): cfg.extend(("--cfg", line.split("=", 1)[1]))
    archive = scratch / f"lib{name}.rlib"
    subprocess.run([*rustc, edition, "--crate-name", name, "--crate-type=rlib", *cfg, *externs(depends), "-L", str(scratch), str(directory / "src/lib.rs"), "-o", str(archive)], env=package_env, check=True)
    archives[name] = archive

serde, = [row for row in lock if row["name"] == "serde_json"]
library("serde_core", ("std", "result"), parent=serde)
library("itoa", parent=serde)
library("memchr", ("std", "alloc"), parent=serde)
library("zmij", parent=serde)
library("serde_json", ("std", "raw_value", "float_roundtrip"), ("serde_core", "itoa", "memchr", "zmij"))
source = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/📥️adoption/🌐️download/🦀️.rs"
binary = scratch / "download"
subprocess.run([*rustc, "--edition=2024", "--crate-name", "repo_runtime_download", "--test", *externs(("serde_json",)), "-L", str(scratch), str(source), "-o", str(binary)], env=env, check=True)
raise SystemExit(subprocess.run([str(binary)], env=env).returncode)
