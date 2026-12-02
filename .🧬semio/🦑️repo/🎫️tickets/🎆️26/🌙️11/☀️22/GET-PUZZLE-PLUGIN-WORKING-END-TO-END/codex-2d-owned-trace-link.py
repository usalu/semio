#!/usr/bin/env python3
"""🧷️ Rebuild one diagnostic integration test against its completed Cargo artifacts."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tomllib

root = Path.cwd()
output = Path(__file__).resolve().parent / "🗑️generated"
build = output / "current-native" / "b" / "debug" / "build"
owner = "semio-s-artifact-puzzle-2d-text-inverse"
artifact = build / owner / "6d0e2eda786fd915" / "fingerprint"
manifest = next(root.glob(
    "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/**/🔤️text/↩️inverse/📦️packages/🦀️rust/Cargo.toml"
))
source = (manifest.parent / "../../../../../../🚪️io/📤️export/📦️owned/🧪️tests/🦀️.rs").resolve()
rustc = root / ".cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin/rustc"
target = output / "codex-2d-owned-trace"

index = {}
cleared = {}
for entry in build.glob("*/*/fingerprint/lib-*"):
    if entry.suffix == ".json":
        continue
    size = entry.stat().st_size
    if size == 0:
        cleared.setdefault(entry.name, []).append(entry)
    if size != 16:
        continue
    try:
        signature = int.from_bytes(bytes.fromhex(entry.read_text()), "little")
    except ValueError:
        continue
    index.setdefault(signature, []).append(entry)


def external(signature, name):
    candidates = index.get(signature, [])
    matches = [path for path in candidates if path.name == f"lib-{name}"]
    if len(matches) == 1:
        return matches[0]
    if len(candidates) == 1:
        return candidates[0]
    rebuilding = cleared.get(f"lib-{name}", [])
    if not candidates and len(rebuilding) == 1:
        return rebuilding[0]
    raise ValueError(f"{name} has {len(candidates)} matching compiled libraries")


def library(entry):
    directory = entry.parent.parent / "out"
    name = entry.name.removeprefix("lib-")
    variant = entry.parent.parent.name
    for extension in (".rlib", ".so", ".dylib", ".dll"):
        path = directory / f"lib{name}-{variant}{extension}"
        if path.is_file():
            return path
    raise FileNotFoundError(f"{name} at {variant}")


def dependencies(path):
    return [(name, external(signature, name))
            for _, name, _, signature in json.loads(path.read_text())["deps"]
            if name != "build_script_build"]


unit = artifact / "test-integration-test-owned-text.json"
test_name = "owned_text"
test_filter = []
if sys.argv[1:] == ["--lease-unit"]:
    owner = "semio-plugin-operation"
    manifest = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️cancellation/📦️packages/🦀️rust/Cargo.toml"
    source = manifest.parent / tomllib.loads(manifest.read_text())["lib"]["path"]
    unit = build / owner / "87faa32c074e7661" / "fingerprint" / "lib-semio_plugin_operation.json"
    target = output / "codex-plugin-cancellation-lease-unit"
    test_name = "semio_plugin_operation"
    test_filter = ["cancellation_lease_tests"]
if sys.argv[1:] and sys.argv[1] in ("--original-emission", "--original-emission-profile",
                                   "--original-emission-narrow", "--original-emission-deadline"):
    owner = "semio-plugin-tests-16"
    plugin = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
    manifest = plugin / "🧷️companions/🥝️tests-16/📦️packages/🦀️rust/Cargo.toml"
    source = plugin / "🧪️tests/📤️original-emission/🦀️.rs"
    unit = build / owner / "7ca4a0a88734e8b3" / "fingerprint" / "test-integration-test-original-emission.json"
    target = output / "codex-plugin-original-emission-test"
    test_name = "original_emission"
direct = dependencies(unit)
if sys.argv[1:] == ["--snapshot-staging"]:
    owner = "semio-framework-value-snapshot-read"
    member = root / "🧰️framework/🔨️modules/🌱️value/📸️snapshot/👁️read"
    manifest = member / "📦️packages/🦀️rust/Cargo.toml"
    test = member / "🪜️staging/🧪️tests/🦀️.rs"
    source = output / "snapshot-staging-law.rs"
    source.write_text(
        "use semio_framework_value::{RetainedAllocationEffect, RetainedCloneStep, RetainedWorkOutcome, ValueError};\n"
        "use semio_framework_value_snapshot_read::{ErasedSnapshotRead, SnapshotReadRegistryHandle, SnapshotReadSourceStaging};\n"
        f'#[path="{test}"] mod snapshot_staging;\n'
    )
    target = output / "codex-snapshot-staging-law"
    test_name = "snapshot_staging_law"
    direct = [(name, entry) for name, entry in direct
              if name in ("semio_framework_value", "serde_json")]
    for package, variant in ((owner, "475d0585cc7f5b2d"),
                             ("semio-framework-value-clone-source-testing", "b2cced62ce237e1f")):
        name = package.replace("-", "_")
        direct.append((name, build / package / variant / "fingerprint" / f"lib-{name}"))
paths = sorted({path.parent for extension in ("rlib", "so", "dylib", "dll")
                for path in build.glob(f"*/*/out/lib*.{extension}")})
print(f"Resolved {len(direct)} direct libraries across {len(paths)} Cargo artifact directories.", flush=True)
if sys.argv[1:] == ["--plan"]:
    sys.exit(0)
env = dict(os.environ, CARGO_MANIFEST_DIR=str(manifest.parent), CARGO_MANIFEST_PATH=str(manifest),
           CARGO_PKG_NAME=owner, CARGO_PKG_VERSION="0.1.0", RUST_MIN_STACK="134217728",
           ZIG_GLOBAL_CACHE_DIR=str(output / "zig"), ZIG_LOCAL_CACHE_DIR=str(output / "zig-local"))


def build_crate(name, options, inputs, destination, dependencies, fingerprint):
    command = [str(rustc), "--crate-name", name, "--edition=2021", *options,
               "-C", "symbol-mangling-version=hashed", "-C", "debuginfo=1",
               "-Z", "unstable-options", "-Z", "threads=1", "-Z", "no-parallel-backend",
               str(inputs), "-o", str(destination)]
    for path in paths:
        command.extend(("-L", f"dependency={path}"))
    for feature in json.loads(json.loads(fingerprint.read_text())["features"]):
        command.extend(("--cfg", f'feature="{feature}"'))
    for dependency, path in dependencies:
        if path.suffix == ".rlib" and path.with_suffix(".rmeta").is_file():
            command.extend(("--extern", f"{dependency}={path.with_suffix('.rmeta')}"))
        command.extend(("--extern", f"{dependency}={path}"))
    result = subprocess.run(command, cwd=manifest.parent, env=env)
    if result.returncode:
        sys.exit(result.returncode)


current = None
crate_name = owner.replace("-", "_")
if sys.argv[1:] in (["--current-owner"], ["--reuse-owner"]):
    current = output / f"lib{crate_name}-codex-current.rlib"
    if sys.argv[1:] == ["--current-owner"]:
        entry = next(entry for name, entry in direct if name == crate_name)
        metadata = entry.with_suffix(".json")
        owner_source = manifest.parent / tomllib.loads(manifest.read_text())["lib"]["path"]
        print("Compiling the current Puzzle 2D owner with its native dependency artifacts.", flush=True)
        build_crate(crate_name, ["--crate-type=rlib", "-Cmetadata=codex_owned_current"], owner_source, current,
                    [(name, library(dependency)) for name, dependency in dependencies(metadata)], metadata)
    target = target.with_name(target.name + "-current")
test_options = ["--test"]
if sys.argv[1:] == ["--original-emission-deadline"]:
    traced = source.read_text()
    before = "scope.with_deadline_after_clock_reads(reads,|cx|emission_turn!(cx)).unwrap()"
    diagnostics = """scope.with_deadline_after_clock_reads(reads,|cx|emission_turn!(cx)).unwrap_or_else(|error| {
        let built = app.tools.original_emission_result.is_some();
        let construction = app.tools.original_emission_construction.as_mut().expect("handoff construction");
        eprintln!("DEADLINE {reads} candidate={built} failed={} settling={} interrupted={}: {error:?}",
            construction.is_failed(), construction.settling(), construction.frame_interrupted());
        let mut failure = None;
        if construction.take_failure_into_step(&mut failure, scope.cx()).unwrap() {
            eprintln!("CONSTRUCTION {:?}", failure.as_ref().unwrap());
            let mut active = None;
            assert!(artifact_app_laws::retire_fixture_owned(&mut failure, &mut active, policy.close, scope.cx()).unwrap());
        }
        scope.retire_failure(error);
        panic!("expired original emission handoff");
    })"""
    assert traced.count(before) == 1
    traced = traced.replace('include_str!("🔣️.json")', f'include_str!("{source.with_name("🔣️.json")}")')
    source = output / "original-emission-deadline.rs"
    source.write_text(traced.replace(before, diagnostics))
    target = target.with_name(target.name + "-deadline")
    test_filter = ["a_deadline_between_receipt_build_and_retirement_holds_the_built_result", "--exact"]
if sys.argv[1:] == ["--original-emission-narrow"]:
    traced = source.read_text()
    before = "let (_,heap,posted)=observed_emission_turn(&mut scope,|cx|{"
    after = "});\n            assert_eq!(heap,(posted.retained_capacity_bytes"
    assert traced.count(before) == traced.count(after) == 1
    witness = (
        "app.tools.tool_operations.get(operation).map(|op| (op.publication_progress, op.tool_stage as u8, "
        "op.pending_artifact_publication.as_ref().and_then(|pending| match pending { "
        "semio_plugin_composition_publication::PendingArtifactStorePublication::Artifact(publish) => "
        "Some((publish.phase(), publish.progress(), publish.digest_witness())), _ => None })))"
    )
    traced = traced.replace('include_str!("🔣️.json")', f'include_str!("{source.with_name("🔣️.json")}")')
    traced = traced.replace(before,
        f"let before = {witness};\n"
        'let limit: usize = std::env::var("PUZZLE_PUBLICATION_ITEMS").unwrap().parse().unwrap();\n'
        + before + "\nlet mut grant = cx.retained_grant(); grant.maximum_items = grant.maximum_items.min(limit);\n"
        + "cx.with_retained_loan(grant, |cx| {")
    traced = traced.replace(after, "}) });\n"
        + f'if turn < 24 {{ eprintln!("TURN {{turn}} state {{before:?}} -> {{:?}}, heap {{heap:?}}, receipt {{posted:?}}", {witness}); }}\n'
        + "assert_eq!(heap,(posted.retained_capacity_bytes")
    source = output / "original-emission-narrow.rs"
    source.write_text(traced)
    target = target.with_name(target.name + "-narrow")
if sys.argv[1:] == ["--original-emission-profile"]:
    profiler = output / "libpuzzle_heap_probe.so"
    subprocess.run(["cc", "-g", "-O0", "-shared", "-fPIC",
                    str(output.parent / "original-emission-allocation-probe.c"), "-o", str(profiler)],
                   env=env, check=True)
    test_options.extend(("-L", f"native={output}", "-l", "dylib=puzzle_heap_probe"))
    traced = source.read_text()
    before = "let (_,heap,posted)=observed_emission_turn"
    after = "assert_eq!(heap,(posted.retained_capacity_bytes"
    assert traced.count(before) == traced.count(after) == 1
    traced = traced.replace('include_str!("🔣️.json")', f'include_str!("{source.with_name("🔣️.json")}")')
    traced = ('unsafe extern "C" { fn puzzle_heap_trace_start(); fn puzzle_heap_trace_stop(); }\n'
              + traced.replace(before, "if turn == 0 { unsafe { puzzle_heap_trace_start() }; }\n" + before)
                       .replace(after, "if turn == 0 { unsafe { puzzle_heap_trace_stop() }; }\n" + after))
    source = output / "original-emission-profile.rs"
    source.write_text(traced)
    target = target.with_name(target.name + "-profile")
    test_filter = ["genuine_original_emission_intake_publishes_with_borrowed_caller_and_retires_real_ack", "--exact"]
build_crate(test_name, test_options, source, target,
            [(name, current if current is not None and name == crate_name else library(entry))
             for name, entry in direct], unit)
env["RUST_BACKTRACE"] = "1"
if sys.argv[1:] == ["--original-emission-narrow"]:
    test_filter = ["genuine_original_emission_intake_publishes_with_borrowed_caller_and_retires_real_ack", "--exact"]
    for limit in (3, 4, 5, 6, 8, 12, 16, 24, 32, 48, 64):
        logfile = output / f"original-emission-items-{limit}.log"
        with logfile.open("w") as log:
            try:
                result = subprocess.run([str(target), *test_filter, "--nocapture", "--test-threads=1"],
                                        stdout=log, stderr=subprocess.STDOUT, cwd=manifest.parent,
                                        env=dict(env, PUZZLE_PUBLICATION_ITEMS=str(limit)), timeout=20)
                print(limit, result.returncode, flush=True)
            except subprocess.TimeoutExpired:
                print(limit, "timeout", flush=True)
    sys.exit(0)
if sys.argv[1:] == ["--original-emission-profile"]:
    env["LD_PRELOAD"] = str(profiler)
sys.exit(subprocess.run(
    [str(target), *test_filter, "--nocapture", "--test-threads=1"], cwd=manifest.parent, env=env
).returncode)
