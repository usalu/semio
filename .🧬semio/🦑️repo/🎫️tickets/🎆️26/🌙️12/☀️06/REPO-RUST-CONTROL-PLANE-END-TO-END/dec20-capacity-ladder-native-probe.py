"""Bounded metadata check of the actual native ledger and Fleet status reader."""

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
parser.add_argument("archive", type=Path)
parser.add_argument("rustc", type=Path)
parser.add_argument("--compile", action="store_true")
args = parser.parse_args()
root = Path.cwd()
capacity = root / "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity"
context = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/🔌️context"
compiler = args.rustc.resolve(strict=True)
archive = args.archive.resolve(strict=True)
target = compiler.parent.parent / "lib/rustlib/aarch64-apple-darwin/lib"
scratch = Path(__file__).parent / "🗑️generated"
extensions = (".rmeta", ".dylib", ".so", ".dll")
package_names = (
    "semio_framework_repo_fleet_status_reader_context",
    "semio_framework_filesystem_workspace",
    "semio_framework_physical_lock",
    "semio_framework_process_identity",
    "semio_framework_process_owned_child",
)


def physical_bytes(path, maximum, expected_digest=None):
    with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW), "rb") as stream:
        before = os.fstat(stream.fileno())
        assert stat.S_ISREG(before.st_mode) and before.st_size <= maximum
        data = stream.read(before.st_size + 1)
        stamp = lambda row: (row.st_dev, row.st_ino, row.st_size, row.st_ctime_ns, row.st_mtime_ns)
        assert len(data) == before.st_size and stamp(before) == stamp(os.fstat(stream.fileno())) == stamp(path.lstat())
        if expected_digest is not None:
            assert sha256(data).hexdigest() == expected_digest, path
        return data


def document(path):
    return json.loads(physical_bytes(path, 1024 * 1024))


def metadata_receipt(path):
    return Path(str(path) + (".semio-deps" if path.suffix == ".rmeta" else ".semio-iface"))


def verify_record(path):
    sidecar = metadata_receipt(path)
    evidence = document(Path(str(path) + ".semio-key"))
    key, digest = evidence["key"], evidence["sha256"]
    directory = archive.parents[3] / "e" / key[:2] / key
    receipts = [document(entry) for entry in sorted(directory.glob("*.json"))[-16:]]
    name = path.name.rsplit("-", 1)[0] + "@@semio-extra@@" + path.suffix
    outputs = [row for receipt in receipts if receipt["key"] == key and receipt["version"] == 1
               for row in receipt["outputs"]]
    sizes = {row["bytes"] for row in outputs if row["name"] == name and row["sha256"] == digest}
    if path.suffix == ".rmeta":
        binding = sha256(physical_bytes(sidecar, 1024 * 1024)).hexdigest()
        assert any(row["name"] == name + ".semio-deps" and row["sha256"] == binding for row in outputs), sidecar
    else:
        assert document(sidecar)["sha256"] == digest, sidecar
    assert len(sizes) == 1, (path, key, digest)
    return digest, sizes.pop()


index = {}
decoder = json.JSONDecoder()
needle = '{"reason":"compiler-artifact"'
for line in args.producer.open(encoding="utf-8"):
    start = line.find(needle)
    if start < 0:
        continue
    try:
        row, _ = decoder.raw_decode(line[start:])
    except json.JSONDecodeError:
        continue
    for path in map(Path, row["filenames"]):
        if path.is_relative_to(archive) and path.suffix in extensions and path.is_file():
            index.setdefault(path.stem.removeprefix("lib").rsplit("-", 1)[0], set()).add(path)

selected = {}
required = set()
for label in package_names:
    owner, = index[label]
    record = document(metadata_receipt(owner))
    digest, size = verify_record(owner)
    selected[owner.name] = owner, digest, size
    required.update(tuple(dependency) for dependency in record["dependencies"])

for stem, svh in sorted(required):
    if any((target / ("lib" + stem + extension)).is_file() for extension in (*extensions, ".rlib")):
        continue
    matches = {}
    for artifact in sorted(index.get(stem.rsplit("-", 1)[0], ())):
        for path in (artifact, artifact.with_name("lib" + stem + artifact.suffix)):
            sidecar = metadata_receipt(path)
            if sidecar.is_file() and document(sidecar)["svh"] == svh:
                digest, size = verify_record(path)
                matches[digest] = path, size
    if len(matches) != 1:
        raise RuntimeError(f"No unique completed dependency for {stem} {svh}")
    (digest, (path, size)), = matches.items()
    selected["lib" + stem + path.suffix] = path, digest, size

total = sum(row[2] for row in selected.values())
assert total < 128 * 1024 * 1024
domains = (capacity / "📏️decision", capacity / "🎫️gate/🧒️child", capacity / "🎫️gate", context)
manifests = {domain: domain / "📦️packages/🦀️rust/Cargo.toml" for domain in domains}
packages = {domain: tomllib.loads(manifest.read_text()) for domain, manifest in manifests.items()}
local = {package["package"]["name"].replace("-", "_") for package in packages.values()}
direct = {data.get("package", name).replace("-", "_")
          for package in packages.values()
          for name, data in {**package["dependencies"], **package.get("dev-dependencies", {})}.items()} - local
direct_archive_names = {}
for label in direct:
    candidates = {digest: name for name, (_, digest, _) in selected.items()
                  if Path(name).stem.removeprefix("lib").rsplit("-", 1)[0] == label}
    if len(candidates) != 1:
        raise RuntimeError(f"No unique direct dependency identity for {label}")
    direct_archive_names[label], = candidates.values()
print(f"Completed artifact inventory: {len(selected)} exact Rust members, {total:,} bytes.", flush=True)

if args.compile:
    if not os.environ.get("SEMIO_HOST_CAPACITY_GRANT"):
        raise RuntimeError("The live metadata probe must run within repo capacity run")
    scratch.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=scratch, prefix="ld-") as directory:
        stage = Path(directory)
        dependencies = stage / "archived"
        dependencies.mkdir()
        for name, (path, digest, size) in selected.items():
            data = physical_bytes(path, size, digest)
            destination = dependencies / name
            destination.write_bytes(data)
            destination.chmod(0o444)
        del data
        live = {}

        def verify(domain, test=False):
            manifest = manifests[domain]
            package = packages[domain]
            name = package["package"]["name"].replace("-", "_")
            source = (manifest.parent / package["lib"]["path"]).resolve()
            options = {**package["dependencies"], **(package.get("dev-dependencies", {}) if test else {})}
            extern = []
            for alias, details in options.items():
                crate = details.get("package", alias).replace("-", "_")
                path = live.get(crate) or dependencies / direct_archive_names[crate]
                extern.append(f"--extern={alias.replace('-', '_')}={path}")
            output = stage / ("lib" + name + ("_test" if test else "") + ".rmeta")
            environment = dict(os.environ, CARGO_MANIFEST_DIR=str(manifest.parent),
                               CARGO_PKG_NAME=package["package"]["name"])
            subprocess.run(
                [str(compiler), "--edition=2021", "--emit=metadata", f"--crate-name={name}",
                 *(["--test"] if test else ["--crate-type=rlib"]), "-L", f"dependency={dependencies}",
                 "-L", f"dependency={stage}", *extern, str(source), "-o", str(output)],
                env=environment, timeout=30, check=True,
            )
            assert output.stat().st_size > 0
            if not test:
                live[name] = output
            print(f"Checked {name}{' native fixtures' if test else ''} with Cargo-free pinned metadata.", flush=True)

        verify(capacity / "📏️decision")
        verify(capacity / "🎫️gate/🧒️child")
        verify(capacity / "🎫️gate")
        verify(capacity / "🎫️gate", test=True)
        verify(context)
