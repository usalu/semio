"""🔎️ Compare current native lease admission with a TypeScript-written private machine-control store."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

root = Path.cwd()
process = (root / sys.argv[1]).resolve()
custody = (root / sys.argv[2]).resolve()
ticket = Path(__file__).parent
archive = root / ".cache/b/r/m/u/l/q606e72/release"
toolchain = Path("/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin")
compiler = toolchain / "bin/rustc"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
producer = root / ".cache/f/runs/20261216T125239814Z-19071-sbxc0a/output.log"
environment = dict(os.environ, SDKROOT="/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk")
lease = process / "🔒️leases/🗃️transaction"
fence = process / "🔒️leases/📦️namespace/🚧️fence"

def artifacts():
    needle = '{"reason":"compiler-artifact"'
    decoder = json.JSONDecoder()
    selected = {}
    for line in producer.open(encoding="utf-8", errors="replace"):
        if needle not in line:
            continue
        row, _ = decoder.raw_decode(line[line.index(needle):])
        for filename in row["filenames"]:
            path = Path(filename)
            if path.suffix in (".rlib", ".rmeta", ".dylib", ".so", ".dll") and path.is_relative_to(archive):
                selected.setdefault(path.stem.removeprefix("lib"), {})[path.suffix] = path
    return selected

index = artifacts()
emitted = {}
macros = {}
for artifact, paths in index.items():
    label = artifact.rpartition("-")[0]
    meta = paths.get(".rmeta")
    if meta is None:
        macros.setdefault(label, []).append(paths)
    else:
        sidecar = meta.with_suffix(".rmeta.semio-deps")
        if sidecar.is_file():
            observed = json.loads(sidecar.read_text())
            emitted.setdefault((label, observed["svh"]), []).append(paths)

target_lib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
same_archives = {}
labels = ["semio_framework_repo_cache_budget", "semio_framework_process_lease_transaction", "semio_framework_repo_cache_custody"]
documents = (root / sys.argv[sys.argv.index("--documents") + 1]).resolve() if "--documents" in sys.argv else None
document_label = "semio_framework_repo_graph_generation_reader"
live_receipts = "--live-receipts" in sys.argv
store_label = "semio_framework_repo_cache_store"
attachment_corpus = "--attachment-corpus" in sys.argv
if live_receipts or attachment_corpus:
    labels.append(store_label)
if documents is not None:
    labels.append(document_label)
for label in labels:
    candidates = [paths[".rmeta"] for name, paths in index.items()
                  if name.rpartition("-")[0] == label and {".rlib", ".rmeta"} <= paths.keys()]
    if len(candidates) != 1:
        raise RuntimeError(f"No unique producer root for {label}: {candidates}")
    receipt = json.loads(candidates[0].with_suffix(".rmeta.semio-deps").read_text())
    selected = {}
    for stem, svh in receipt["dependencies"]:
        name = stem.rpartition("-")[0]
        if any((target_lib / f"lib{stem}{kind}").is_file() for kind in (".rmeta", ".rlib", ".dylib")):
            continue
        matches = emitted.get((name, svh)) or macros.get(name, [])
        if len(matches) != 1:
            raise RuntimeError(f"No unique producer dependency for {stem} {svh}: {matches}")
        selected[stem] = {kind: path.resolve(strict=True) for kind, path in matches[0].items()}
    same_archives[label] = selected

def rust_args(label):
    closure = same_archives[label]
    args = [str(compiler), "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}"]
    for directory in sorted({path.parent for paths in closure.values() for path in paths.values()}):
        args.extend(["-L", f"dependency={directory}"])
    return args

def resolved_externs(label, manifest, overrides=None):
    text = manifest.read_text()
    dependency_keys = text.split("[dependencies]\n", 1)[1].split("\n[", 1)[0]
    target_header = "[target.'cfg(target_os = \"macos\")'.dependencies]\n"
    if target_header in text:
        dependency_keys += "\n" + text.split(target_header, 1)[1].split("\n[", 1)[0]
    dependencies = re.findall(r"^([a-z0-9_-]+) =", dependency_keys, re.M)
    direct = []
    for dependency in dependencies:
        crate = dependency.replace("-", "_")
        if overrides and crate in overrides:
            direct.append(f"--extern={crate}={overrides[crate]}")
            continue
        matches = [paths for name, paths in same_archives[label].items() if name.rpartition("-")[0] == crate]
        if len(matches) != 1:
            raise RuntimeError(f"No unique direct dependency for {crate}: {matches}")
        direct.extend(f"--extern={crate}={matches[0][kind]}" for kind in (".rmeta", ".rlib") if kind in matches[0])
    return direct

def call(command):
    result = subprocess.run(command, env=environment)
    if result.returncode:
        raise SystemExit(result.returncode)

generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="nf-", dir=generated) as scratch:
    work = Path(scratch)
    executable = work / "r"
    transaction_label = "semio_framework_process_lease_transaction"
    transaction_archive = work / f"lib{transaction_label}.rlib"
    args = rust_args(transaction_label)
    externs = resolved_externs(transaction_label, lease / "📦️packages/🦀️rust/Cargo.toml")
    if attachment_corpus:
        store = custody.parent
        manifest = store / "📦️packages/🦀️rust/Cargo.toml"
        serde_archive = [paths for name, paths in same_archives[store_label].items()
                         if name.rpartition("-")[0] == "serde_json" and {".rlib", ".rmeta"} <= paths.keys()]
        if len(serde_archive) != 1:
            raise RuntimeError(f"No unique serde_json dependency: {serde_archive}")
        serde_externs = [f"--extern=serde_json={serde_archive[0][kind]}" for kind in (".rmeta", ".rlib")]
        call([*rust_args(store_label), "--edition=2021", "--crate-name", store_label, "--test",
              *resolved_externs(store_label, manifest), *serde_externs,
              str(store / "🦀️.rs"), "-o", str(executable)])
        environment["SEMIO_TEST_ARTIFACT_DIR"] = str(work)
        call([str(executable), "matches_original_attachment_corpus", "--nocapture"])
        raise SystemExit(0)

    call([*args, "--edition=2021", "--crate-name", transaction_label, "--crate-type=rlib", "-Cmetadata=nativeleasefence",
          *externs, str(lease / "🦀️.rs"), "-o", str(transaction_archive)])
    if live_receipts:
        store = custody.parent
        manifest = store / "📦️packages/🦀️rust/Cargo.toml"
        current = work / f"lib{store_label}.rlib"
        store_args = rust_args(store_label)
        call([*store_args, "--edition=2021", "--crate-name", store_label, "--crate-type=rlib",
              "-Cmetadata=nativelivereceipt", *resolved_externs(store_label, manifest),
              str(store / "🦀️.rs"), "-o", str(current)])
        call([*store_args, *args[4:], "--edition=2021", f"--extern={store_label}={current}",
              f"--extern={transaction_label}={transaction_archive}", str(ticket / "native-live-receipt-read.rs"),
              "-o", str(executable)])
        call([str(executable), str(root), *sys.argv[sys.argv.index("--live-receipts") + 1:]])
        raise SystemExit(0)

    call([*args, "--edition=2021", f"--extern={transaction_label}={transaction_archive}",
          str(fence / "🧪️tests/native-read.rs"), "-o", str(executable)])

    custody_executable = []
    if "--custody" in sys.argv[3:]:
        budget = custody.parents[2]
        budget_label = "semio_framework_repo_cache_budget"
        budget_manifest = budget / "📦️packages/🦀️rust/Cargo.toml"
        budget_archive = work / f"lib{budget_label}.rlib"
        call([*rust_args(budget_label), "--edition=2021", "--crate-name", budget_label, "--crate-type=rlib",
              "-Cmetadata=nativeleasebudget", *resolved_externs(budget_label, budget_manifest), str(budget / "🦀️.rs"), "-o", str(budget_archive)])
        label = "semio_framework_repo_cache_custody"
        manifest = custody / "📦️packages/🦀️rust/Cargo.toml"
        archive = work / f"lib{label}.rlib"
        direct = resolved_externs(label, manifest, {transaction_label: transaction_archive, budget_label: budget_archive})
        call([*rust_args(label), "--edition=2021", "--crate-name", label, "--crate-type=rlib", "-Cmetadata=nativeleasecustody",
              *direct, str(custody / "🦀️.rs"), "-o", str(archive)])
        executable_custody = work / "c"
        call([*rust_args(label), "--edition=2021", "-L", f"dependency={work}", f"--extern={label}={archive}",
              str(ticket / "native-lease-custody-worker.rs"), "-o", str(executable_custody)])
        custody_executable.append(str(executable_custody))
        if documents is not None:
            document_manifest = documents / "📦️packages/🦀️rust/Cargo.toml"
            document_externs = resolved_externs(document_label, document_manifest, {label: archive})
            call([*rust_args(document_label), "--edition=2021", "--crate-name", document_label, "--crate-type=rlib",
                  "--emit=metadata", "-L", f"dependency={work}", *document_externs, str(documents / "🦀️.rs"),
                  "-o", str(work / "documents.rmeta")])

    oracle = work / "proof.ts"
    authored = (ticket / "native-lease-fence-cross-runtime.ts").read_text()
    authored = authored.replace("__LEASE_IMPORT__", json.dumps(str(process / "🔒️leases/🟦️.ts"), ensure_ascii=False))
    authored = authored.replace("__FENCE_IMPORT__", json.dumps(str(fence / "🟦️.ts"), ensure_ascii=False))
    authored = authored.replace("__FIXTURE__", json.dumps(str(fence / "🧪️tests/native-admission.json"), ensure_ascii=False))
    oracle.write_text(authored)
    call(["bun", str(oracle), str(executable), str(work), *custody_executable])
