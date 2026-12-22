import hashlib
import json
import sys
import tarfile
import tomllib
from pathlib import Path, PurePosixPath

lockfile, cargo_home = map(Path, sys.argv[1:])
with lockfile.open("rb") as stream:
    packages = tomllib.load(stream)["package"]
registry = cargo_home / "registry"
indexes = sorted(path.name for path in (registry / "cache").iterdir() if path.is_dir())
bad = {}
checked = 0

def digest(stream):
    return hashlib.file_digest(stream, "sha256").hexdigest()

for package in packages:
    if "source" not in package:
        continue
    name = f'{package["name"]}-{package["version"]}'
    checked += 1
    for index in indexes:
        artifact = registry / "cache" / index / f"{name}.crate"
        if not artifact.is_file():
            continue
        with artifact.open("rb") as archive_stream:
            if digest(archive_stream) != package["checksum"]:
                continue
        unpacked = registry / "src" / index / name
        expected = set()
        differences = []
        with tarfile.open(artifact, "r:gz") as archive:
            for entry in archive:
                if entry.isdir():
                    continue
                path = PurePosixPath(entry.name)
                if len(path.parts) < 2 or path.parts[0] != name or ".." in path.parts or not entry.isfile():
                    differences.append(f"unexpected archive entry {entry.name}")
                    continue
                relative = PurePosixPath(*path.parts[1:])
                expected.add(relative.as_posix())
                target = unpacked.joinpath(*relative.parts)
                if not target.is_file() or target.is_symlink():
                    differences.append(f"missing regular file {relative}")
                    continue
                with target.open("rb") as content, archive.extractfile(entry) as shipped:
                    if digest(content) != digest(shipped):
                        differences.append(f"different bytes {relative}")
        actual = {item.relative_to(unpacked).as_posix() for item in unpacked.rglob("*") if item.is_file() or item.is_symlink()}
        differences.extend(f"extra file {path}" for path in sorted(actual - expected - {".cargo-ok"}))
        if differences:
            bad[name] = differences[:8]
        break
    else:
        bad[name] = ["checksum-matched archive missing"]

print(json.dumps({"packages": checked, "differences": bad}, ensure_ascii=False))
