"""📦 Preserve finished native compiler files in verified fleet scratch archives."""
import gzip
from hashlib import sha256
import json
import os
from pathlib import Path
import shutil
import sys
import tarfile
import tempfile

generated = Path(__file__).resolve().parent / "🗑️generated"
flow = sys.argv[2:] == ["--flow-superseded"]
dependencies = flow or sys.argv[2:] == ["--dependency-archives"]
kind = "flow" if flow else "wgpu"
lane = generated / f"native-{kind}"
pool = Path(sys.argv[1]).resolve(strict=True)
marker = generated / f"native-{kind}-scratch.path"
if shutil.disk_usage(pool).free < 20 << 30:
    raise RuntimeError("Insufficient fleet scratch space")
protected = set()
if flow:
    completed = False
    with (generated / "flow-native-build.log").open() as log:
        for line in log:
            if not line.startswith("{"):
                continue
            row = json.loads(line)
            if row.get("reason") == "compiler-artifact":
                protected.update(Path(file).resolve() for file in row.get("filenames", ()))
            if row.get("reason") == "build-finished":
                completed = row.get("success") is True
    if not completed or not protected:
        raise RuntimeError("Flow Cargo build has no completion receipt or artifact inventory")
elif "Finished `prototype` profile" not in (generated / "wgpu-renderer-native-parallel.log").read_text():
    raise RuntimeError("WGPU Cargo build has no completion receipt")
if marker.exists():
    scratch = Path(marker.read_text().strip())
    if scratch.parent != pool or (scratch / ".owner").read_text() != str(lane):
        raise RuntimeError("Cargo scratch ownership changed")
else:
    scratch = Path(tempfile.mkdtemp(prefix=f"procedural3d-native-{kind}-", dir=pool))
    (scratch / ".owner").write_text(str(lane))
    marker.write_text(str(scratch))

def signature(path):
    s = path.lstat()
    return s.st_mode, s.st_ino, s.st_size, s.st_mtime_ns

class CheckedStream:
    def __init__(self, stream):
        self.stream = stream
        self.sha = sha256()

    def read(self, count):
        data = self.stream.read(count)
        self.sha.update(data)
        return data

stage = lane / "build/wasm32-unknown-unknown/prototype"
source = lane / "build" if dependencies else stage / "incremental"
backup = source.with_name(source.name + ".archived")
stem = "superseded-cargo-dependencies" if flow else "cargo-dependencies" if dependencies else "wasm-incremental"
archive = scratch / (stem + ".tar.gz")
pending = scratch / (stem + ".pending")
if archive.is_file() and not source.exists():
    sys.exit(0)
if archive.exists() or pending.exists() or backup.exists() or not source.is_dir() or source.is_symlink():
    raise RuntimeError("Cargo output already moved or changed")

def capture():
    return {
        path: signature(path) for path in sorted(source.rglob("*"))
        if not dependencies or (
            path.suffix in (".rlib", ".rmeta") and not path.is_symlink()
            and path.is_file() and path.stat().st_nlink == 1 and path not in protected
        )
    }

original = capture()
digests = {}
total = 0
reported = 0
print(f"Archiving {len(original)} {kind} {stem} entries", flush=True)
with gzip.open(pending, "xb", compresslevel=1) as stream, tarfile.open(fileobj=stream, mode="w|", dereference=True) as output:
    for path, before in original.items():
        name = path.relative_to(source).as_posix()
        if path.is_symlink():
            raise RuntimeError(f"Unexpected compiler symlink {name}")
        entry = output.gettarinfo(str(path), arcname=name)
        if entry.isfile():
            with path.open("rb") as file:
                reader = CheckedStream(file)
                output.addfile(entry, reader)
            digests[name] = reader.sha.digest()
            total += entry.size
        elif entry.isdir():
            output.addfile(entry)
        else:
            raise RuntimeError(f"Unexpected compiler file type {name}")
        if signature(path) != before:
            raise RuntimeError(f"Cargo source changed: {name}")
        if total >> 30 > reported:
            reported = total >> 30
            print(f"Streamed {reported} GiB of {kind} {stem}", flush=True)

seen = set()
with gzip.open(pending, "rb") as stream, tarfile.open(fileobj=stream, mode="r|") as check:
    for entry in check:
        if not entry.isfile():
            continue
        with check.extractfile(entry) as file:
            reader = CheckedStream(file)
            for _ in iter(lambda: reader.read(2 << 20), b""):
                pass
        if entry.name in seen or digests.get(entry.name) != reader.sha.digest():
            raise RuntimeError(f"Scratch archive changed: {entry.name}")
        seen.add(entry.name)
    while stream.read(2 << 20):
        pass
if seen != digests.keys() or capture() != original:
    raise RuntimeError("Cargo inputs changed during verification")
pending.rename(archive)
if dependencies:
    for path, before in original.items():
        if signature(path) != before:
            raise RuntimeError(f"Cargo archive changed before release: {path}")
        path.unlink()
else:
    source.rename(backup)
    shutil.rmtree(backup)
print(f"Preserved {len(seen)} {kind} {stem} files and reclaimed {total} bytes at {archive}", flush=True)
