#!/usr/bin/env python3
"""Compile the grouped enum fixture against a retained native Cargo dependency cohort."""

import json
import os
from pathlib import Path
import subprocess
import sys


ROOT = Path.cwd()
BUILD = Path(sys.argv[1]).resolve()
DERIVE = ROOT / "🧰️framework/🔨️modules/🌱️value/✨️derive"
OUTPUT = Path(__file__).parent / "🗑️generated/grouped-dispatch/native-test"
OUTPUT.mkdir(parents=True, exist_ok=True)
NATIVE_EXTENSION = {"darwin": "dylib", "win32": "dll"}.get(sys.platform, "so")
RUSTC = ["rustc", "--edition=2024"]


def fingerprint(artifact):
    name, _ = artifact.name.removeprefix("lib").rsplit("-", 1)
    return artifact.parent.parent / "fingerprint" / f"lib-{name}"


def dependencies(artifact):
    metadata = json.loads(fingerprint(artifact).with_suffix(".json").read_text())
    return {name: identifier for _, name, _, identifier in metadata["deps"]}


def artifacts(package, extension="rlib"):
    pattern = f"*/out/lib{package.replace('-', '_')}-*.{extension}"
    return [path for path in (BUILD / package).glob(pattern) if fingerprint(path).exists()]


def cached_dependency(dependent, crate, extension="rlib"):
    identifier = dependencies(dependent)[crate]
    package = crate if crate == "serde_json" else crate.replace("_", "-")
    for artifact in artifacts(package, extension):
        if int.from_bytes(bytes.fromhex(fingerprint(artifact).read_text()), "little") == identifier:
            return artifact
    raise RuntimeError(f"Missing dependency {crate} of {dependent}")


def compile(crate, src, output, externs, kind):
    command = [*RUSTC, "--crate-name", crate, *kind, str(src), "-o", str(output)]
    for path in BUILD.glob("*/*/out"):
        command.extend(("-L", f"dependency={path.relative_to(ROOT)}"))
    for name, artifact in externs.items():
        command.extend(("--extern", f"{name}={artifact}"))
        metadata = artifact.with_suffix(".rmeta")
        if metadata.exists():
            command.extend(("--extern", f"{name}={metadata}"))
    subprocess.run(command, check=True)


def test(proc_macro, name, value_candidates):
    for value in value_candidates:
        try:
            compile("grouped_enum", DERIVE / "🧪️tests/🧩️grouped-enum/🦀️.rs", OUTPUT / name, {
                "semio_framework_value_derive": proc_macro,
                "semio_framework_value": value,
                "semio_framework_test_fixtures": fixture_reader,
                "serde": serde,
                "serde_json": serde_json,
            }, ["--test"])
        except subprocess.CalledProcessError:
            continue
        return subprocess.run([OUTPUT / name], env=env).returncode, value
    raise RuntimeError(f"Failed to compile {name}")


serde_json, serde = next((json_lib, serde_lib)
    for json_lib in artifacts("serde_json")
    for serde_lib in artifacts("serde")
    if dependencies(json_lib).get("serde_core") == dependencies(serde_lib).get("serde_core")
    and "serde_derive" in dependencies(serde_lib))
fixture_reader = next(iter(artifacts("semio-framework-test-fixtures")))
env = os.environ | {"CARGO_MANIFEST_DIR": str(DERIVE / "📦️packages/🦀️rust")}
baseline = next(iter(artifacts("semio-framework-value-derive", NATIVE_EXTENSION)))
baseline_expansion = cached_dependency(baseline, "semio_framework_value_derive_expansion")
expansion = OUTPUT / "libsemio_framework_value_derive_expansion.rlib"
current = OUTPUT / f"libsemio_framework_value_derive.{NATIVE_EXTENSION}"

baseline_status, value = test(baseline, "grouped_enum_baseline", artifacts("semio-framework-value"))
assert baseline_status == 101, f"Expected the pre-change test to detect the regression, received {baseline_status}"
compile("semio_framework_value_derive_expansion", DERIVE / "⚙️expansion/🦀️.rs", expansion, {
    name: cached_dependency(baseline_expansion, name) for name in ("proc_macro2", "quote", "syn")
}, ["--crate-type=rlib"])
compile("semio_framework_value_derive", DERIVE / "🦀️.rs", current, {
    **{name: cached_dependency(baseline, name) for name in ("proc_macro2", "quote", "syn")},
    "semio_framework_value_derive_expansion": expansion,
}, ["--crate-type=proc-macro", "--extern", "proc_macro"])
current_status, _ = test(current, "grouped_enum_current", [value])
sys.exit(current_status)
