"""Verify the current test-file owner with the completed release's Rust metadata."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import stat
import subprocess
import tempfile
import tomllib

parser = argparse.ArgumentParser()
parser.add_argument("producer", type=Path)
parser.add_argument("lane", type=Path)
parser.add_argument("rustc", type=Path)
parser.add_argument("--inventory-only", action="store_true")
args = parser.parse_args()
workspace = Path.cwd()
task = Path(__file__).parent / "🗑️generated"
build = workspace / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
domain = build / "🔬️test-file"
manifest = domain / "📦️packages/🦀️rust"
lane = args.lane.resolve(strict=True)
compiler = args.rustc.resolve(strict=True)
target = compiler.parent.parent / "lib/rustlib/aarch64-apple-darwin/lib"
extensions = (".rmeta", ".dylib", ".so", ".dll")
max_stage_bytes = 96 * 1024 * 1024
index = {}
decoder = json.JSONDecoder()
needle = '{"reason":"compiler-artifact"'


def physical_bytes(path, maximum):
    with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW), "rb") as stream:
        start = os.fstat(stream.fileno())
        assert stat.S_ISREG(start.st_mode) and start.st_size <= maximum
        data = stream.read(maximum + 1)
        end = os.fstat(stream.fileno())
        identity = lambda row: (row.st_dev, row.st_ino, row.st_size, row.st_mtime_ns, row.st_ctime_ns)
        assert len(data) == start.st_size and identity(start) == identity(end) == identity(path.lstat())
        return data


def document(path):
    return json.loads(physical_bytes(path, 1024 * 1024))


def certified(path, details=None):
    stamp = document(Path(str(path) + ".semio-key"))
    assert stamp["version"] == 1
    key, digest = stamp["key"], stamp["sha256"]
    directory = lane.parents[3] / "e" / key[:2] / key
    receipts = [document(entry) for entry in sorted(directory.glob("*.json"))[-16:]]
    name = path.name.rsplit("-", 1)[0] + "@@semio-extra@@" + path.suffix
    sizes = {row["bytes"] for receipt in receipts
             if receipt["key"] == key and receipt["version"] == 1
             for row in receipt["outputs"] if row["name"] == name and row["sha256"] == digest}
    if details is not None and path.suffix == ".rmeta":
        witness = Path(str(path) + ".semio-deps")
        witness_digest = sha256(physical_bytes(witness, 1024 * 1024)).hexdigest()
        assert any(row["name"] == name + ".semio-deps" and row["sha256"] == witness_digest
                   for receipt in receipts if receipt["key"] == key for row in receipt["outputs"])
    assert len(sizes) == 1, (path, key, digest)
    return digest, sizes.pop()


for line in args.producer.open(encoding="utf-8"):
    offset = line.find(needle)
    if offset < 0:
        continue
    try:
        row, _ = decoder.raw_decode(line[offset:])
    except json.JSONDecodeError:
        continue
    for path in map(Path, row["filenames"]):
        if path.is_relative_to(lane) and path.suffix in extensions and path.is_file():
            label = path.stem.removeprefix("lib").rsplit("-", 1)[0]
            index.setdefault(label, set()).add(path)

owner, = index["semio_framework_repo_test_file_plan"]
owner_details = document(Path(str(owner) + ".semio-deps"))
certified(owner, owner_details)
chosen = {}
for stem, svh in owner_details["dependencies"]:
    if any((target / ("lib" + stem + extension)).is_file() for extension in (*extensions, ".rlib")):
        continue
    label = stem.rsplit("-", 1)[0]
    alternatives = set()
    for path in index.get(label, ()):
        alternatives.update((path, path.with_name("lib" + stem + path.suffix)))
    matches = {}
    for path in sorted(alternatives):
        receipt = Path(str(path) + (".semio-deps" if path.suffix == ".rmeta" else ".semio-iface"))
        if not receipt.is_file():
            continue
        details = document(receipt)
        if details.get("svh") == svh:
            digest, size = certified(path, details)
            if path.suffix != ".rmeta":
                assert digest == details["sha256"]
            matches[digest] = path, size
    if len(matches) != 1:
        raise RuntimeError(f"Exact retained dependency missing or ambiguous: {stem} {svh} {matches}")
    (digest, (path, size)), = matches.items()
    chosen[stem] = path, digest, size

staged_bytes = sum(row[2] for row in chosen.values())
assert staged_bytes <= max_stage_bytes
print(f"Verified completed dependency records for {len(chosen)} Rust artifacts, {staged_bytes:,} bytes.", flush=True)

if not args.inventory_only:
    task.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=task, prefix="tn-") as directory:
        stage = Path(directory)
        by_label = {}
        for stem, (source, digest, size) in chosen.items():
            data = physical_bytes(source, size)
            assert sha256(data).hexdigest() == digest
            destination = stage / ("lib" + stem + source.suffix)
            destination.write_bytes(data)
            destination.chmod(0o444)
            by_label[stem.rsplit("-", 1)[0]] = destination
        specs = tomllib.loads((manifest / "Cargo.toml").read_text())["dependencies"]
        replacements = {"semio_framework_repo_test_file_contract", "semio_framework_repo_build_catalogue"}
        quoted = lambda path: json.dumps(str(path), ensure_ascii=False)
        driver = stage / "driver.rs"
        driver.write_text(
            "extern crate self as semio_framework_repo_test_file_contract;\n"
            "extern crate self as semio_framework_repo_build_catalogue;\n"
            f"#[path = {quoted(domain / '🧬️schema/🦀️.rs')}] mod contract;\n"
            "pub use contract::*;\n"
            f"pub const JSON: &str = include_str!({quoted(build / '⚙️operations/🔣️catalog.json')});\n"
            f"#[path = {quoted(domain / '⌨️command/🦀️.rs')}] mod planner;\n"
        )
        environment = dict(os.environ, CARGO_MANIFEST_DIR=str(manifest))
        names = sorted({name.replace("-", "_") for name in specs} - replacements)
        del data
        subprocess.run(
            ["repo", "capacity", "run", "--memory=512", "--language=en", "--", str(compiler),
             "--edition=2021", "-L", f"dependency={stage}", "--test", "--emit=metadata",
             "--crate-name=semio_framework_repo_test_file_plan", "-Adead_code",
             *(f"--extern={name}={by_label[name]}" for name in names), str(driver), "-o", str(stage / "planner.rmeta")],
            env=environment, timeout=60, check=True,
        )
        print("Current planner and native fixture type-checked with Cargo-free rustc metadata.")
