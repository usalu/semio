"""🔬 Compile the actual stock test and Context consumer against exact retained native dependencies."""
import json
import os
from pathlib import Path
import subprocess
import sys

from importlib import import_module

cached = import_module("check-cached-native")
ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
build = generated / "coverage-native-target/b/debug/build"
framework = Path("🧰️framework/🔨️modules/🧵️job").resolve()
budget = framework / "📬️outcome/🪙️budget"
context = framework / "⏱️context"
fresh_sources = {
    "semio-framework-job-return-budget": budget,
    "semio-framework-job-receiving": framework / "🛬️receiving",
    "semio-framework-job-failure": framework / "⚠️failure",
}
fresh_artifacts = {}
records = {
    int.from_bytes(bytes.fromhex(path.read_text().strip()), "little"): path
    for path in build.glob("*/*/fingerprint/lib-*")
    if not path.suffix and path.stat().st_size == 16
}


def dependencies(record):
    """📚 Read direct compiler-edge identities."""
    meta = json.loads(record.with_suffix(".json").read_bytes())
    return {name: records[identity] for _, name, _, identity in meta["deps"] if name != "build_script_build"}


def compile_crate(package, source, manifest, mode, selected=None):
    """🧪 Use a retained graph that is complete and consistent with the production crate."""
    candidates = sorted((p for p in (build / package).glob("*/fingerprint/lib-*") if not p.suffix),
                        key=lambda p: p.stat().st_mtime, reverse=True)
    for record in candidates:
        if selected is not None and record != selected:
            continue
        try:
            dirs = cached.dependency_graph(record, records)
            direct = dependencies(record)
            if mode == "test":
                contract = direct["semio_framework_value_control_contract"]
                effect = next(p for p in records.values()
                              if p.name == "lib-semio_framework_value_testing_effect_bank"
                              and dependencies(p).get("semio_framework_value_control_contract") == contract
                              and cached.choose_artifact(p).with_suffix(".rlib").is_file())
                serde = next(p for p in records.values() if p.name == "lib-serde_json"
                             and cached.choose_artifact(p).with_suffix(".rlib").is_file()
                             and cached.dependency_graph(p, records))
                direct.update(semio_framework_value_testing_effect_bank=effect, serde_json=serde)
                for extra in effect, serde:
                    dirs |= cached.dependency_graph(extra, records)
            break
        except (ValueError, KeyError, StopIteration):
            continue
    else:
        raise SystemExit(f"No complete dependency snapshot for {package}")
    name = record.name.removeprefix("lib-")
    target = generated / (f"scope-reentry-test-{name}" if mode == "test" else f"lib{name}-scope-reentry-{record.parent.parent.name}.rmeta")
    args = ["rustc", str(source), "--crate-name", name, "--edition", "2021", "-o", str(target)]
    args += ["--test", "-C", "debuginfo=0", "-Z", "threads=1", "-Zno-parallel-backend"] if mode == "test" else ["--crate-type", "lib", "--emit", "metadata"]
    for directory in sorted(dirs):
        args += ["-L", "dependency=" + str(directory)]
    for alias, edge in direct.items():
        build_package = edge.parents[2].name
        if mode == "metadata" and build_package in fresh_sources:
            owner = fresh_sources[build_package]
            if edge not in fresh_artifacts:
                fresh_artifacts[edge] = compile_crate(build_package, owner / "🦀️.rs",
                                                       owner / "📦️packages/🦀️rust", "metadata", edge)
            args += ["-L", "dependency=" + str(generated), "--extern", f"{alias}={fresh_artifacts[edge]}"]
            continue
        artifact = cached.choose_artifact(edge)
        args += ["--extern", f"{alias}={artifact}"]
        linked = artifact.with_suffix(".rlib")
        if mode == "test" and artifact.suffix == ".rmeta" and linked.is_file():
            args += ["--extern", f"{alias}={linked}"]
    print(f"{package} {record.parent.parent.name}", flush=True)
    subprocess.run(args, check=True, env=dict(os.environ, CARGO_MANIFEST_DIR=str(manifest), CARGO_PKG_NAME=package))
    return target


if sys.argv[1] == "test":
    result = compile_crate("semio-framework-job-return-budget", budget / "🦀️.rs", budget / "📦️packages/🦀️rust", "test")
    subprocess.run([str(result), "stock::tests::imported_scope_keeps_the_same_receipts_and_refuses_foreign_sources", "--exact", "--nocapture"], check=True)
else:
    compile_crate("semio-framework-job-context-step", context / "🦀️.rs", context / "🧱️step/📦️packages/🦀️rust", "metadata")
