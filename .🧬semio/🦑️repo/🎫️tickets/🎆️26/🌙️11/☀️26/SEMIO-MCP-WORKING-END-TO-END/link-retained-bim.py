#!/usr/bin/env python3
"""🔗 Rebuild the BIM wrapper and component against the exact retained WASI dependency graph."""
import argparse
import os
from pathlib import Path
import re
import subprocess


ROOT = Path(__file__).resolve().parents[7]
GENERATED = Path(__file__).parent / "🗑️generated"
BUILD = GENERATED / "coverage-wasm-target/b"
COMPOSITION = ROOT / "🌎️hub/🧩️compositions/🏙️bim"
WRAPPER_DEPS = (
    "pack", "semio_framework_async", "semio_s_artifact_bim_model",
    "semio_ui_contract", "semio_framework_job", "semio_framework_value", "semio_os_kernel",
    "semio_plugin", "semio_framework_dispatch_macros", "semio_framework", "semio_framework_schema",
    "serde", "serde_json", "semio_s_artifact_bim_model_bim", "semio_s_artifact_bim_model_schema",
    "semio_s_artifact_bim_model_viewer",
)


def retained_artifacts(seed):
    """📦 Select dependency outputs by the crate suffixes in compiler-emitted metadata."""
    compiler = subprocess.check_output(["rustc", "-Z", "ls=root", str(seed)], text=True)
    if "name semio_hub_bim-" not in compiler or "triple wasm32-wasip2" not in compiler:
        raise ValueError(f"{seed} does not describe the WASI BIM wrapper")
    dependencies = re.findall(r"^\d+ (\w+)-([0-9a-f]{16}) hash ", compiler, re.MULTILINE)
    outputs = {}
    for mode in ("debug/build", "wasm32-wasip2/debug/build"):
        for directory in (BUILD / mode).glob("*/*/out"):
            outputs.setdefault(directory.parent.name, []).append(directory)
    artifacts = {}
    search = set()
    for name, fingerprint in dependencies:
        matches = []
        for directory in outputs.get(fingerprint, []):
            matches.extend(path for path in directory.glob(f"*{name}-{fingerprint}.*")
                           if path.suffix in (".rmeta", ".rlib", ".dylib", ".so", ".dll"))
        if matches:
            if name in WRAPPER_DEPS:
                if name in artifacts:
                    raise ValueError(f"Multiple retained versions of {name} in the BIM wrapper")
                artifacts[name] = matches
            search.update(path.parent for path in matches)
    return artifacts, search


def retained_profile_flags():
    """🎛️ Reuse the profile and linker settings of the previously verified Note component."""
    retained = (GENERATED / "semio_hub_note_component.args").read_text(encoding="utf-8").splitlines()
    flags = []
    for index, value in enumerate(retained):
        if value in ("-C", "-Z") and not retained[index + 1].startswith(("metadata=", "extra-filename=")):
            flags.extend((value, retained[index + 1]))
    return flags + ["-Zno-parallel-backend", "-Zembed-metadata=yes"]


def compile_crate(crate, source, manifest, crate_type, output, artifacts, dependencies, search, metadata):
    """⚙️ Compile a real crate without writing to Cargo's retained build directory."""
    flags = [str(source), "--crate-name", crate, "--edition=2021", "--target=wasm32-wasip2",
             "--crate-type", crate_type, "--emit", "metadata" if metadata else "link",
             "-o", str(output)]
    flags.extend(retained_profile_flags())
    if crate_type == "rlib" and not metadata:
        flags.extend(("-C", "opt-level=0", "-C", "codegen-units=64"))
    for directory in sorted(search):
        flags.extend(("-L", f"dependency={directory}"))
    for dependency in dependencies:
        for artifact in sorted(artifacts[dependency]):
            flags.extend(("--extern", f"{dependency}={artifact}"))
    invocation = output.parent / f"{crate}.args"
    invocation.write_text("\n".join(flags) + "\n", encoding="utf-8")
    workspace = (ROOT / "🌎️hub/Cargo.toml").read_text(encoding="utf-8")
    version = re.search(r'^\[workspace.package\]\nversion = "([^"]+)"', workspace, re.MULTILINE).group(1)
    environment = dict(os.environ, CARGO_MANIFEST_DIR=str(manifest), CARGO_PKG_NAME=crate.replace("_", "-"),
                       CARGO_PKG_VERSION=version)
    return subprocess.run(["rustc", f"@{invocation}"], cwd=ROOT, env=environment, check=False).returncode


def main():
    """🧭 Check the wrapper, or link it followed by the actual component entry point."""
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--metadata-only", action="store_true")
    modes.add_argument("--reuse-wrapper", action="store_true")
    args = parser.parse_args()
    seed = BUILD / "wasm32-wasip2/debug/build/semio-hub-bim/ec30fa7340c6e2d3/out/libsemio_hub_bim-ec30fa7340c6e2d3.rmeta"
    artifacts, search = retained_artifacts(seed)
    wrapper = COMPOSITION / "📦️packages/🦀️rust"
    component = COMPOSITION / "🧩️component"
    output = GENERATED / "retained-bim"
    output.mkdir(parents=True, exist_ok=True)
    library = output / ("libsemio_hub_bim.rmeta" if args.metadata_only else "libsemio_hub_bim.rlib")
    if args.reuse_wrapper:
        if not library.is_file():
            raise FileNotFoundError(library)
        output = GENERATED / "prepared-bim"
        output.mkdir(parents=True, exist_ok=True)
        search.add(library.parent)
    else:
        status = compile_crate("semio_hub_bim", wrapper / "🦀️.rs", wrapper, "rlib", library,
                               artifacts, WRAPPER_DEPS, search, args.metadata_only)
        if status or args.metadata_only:
            return status
    artifacts["semio_hub_bim"] = [library]
    return compile_crate("semio_hub_bim_component", component / "🦀️.rs", component / "📦️packages/🦀️rust",
                         "cdylib", output / "semio_hub_bim_component.wasm", artifacts,
                         ("pack", "semio_hub_bim", "semio_plugin"), search | {output}, False)


if __name__ == "__main__":
    raise SystemExit(main())
