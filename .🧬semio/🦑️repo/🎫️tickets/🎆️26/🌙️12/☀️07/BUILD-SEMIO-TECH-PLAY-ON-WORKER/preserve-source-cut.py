"""🔐 Preserve selected source-cut files in a verified local archive."""

import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import sys
import zipfile


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def main(source, snapshot, temporary, destination, names):
    source = source.resolve(strict=True)
    if not names or len(set(names)) != len(names):
        raise ValueError("Provide unique source paths")
    destination.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    with temporary.open("x+b") as output:
        os.fchmod(output.fileno(), 0o600)
        manifest = {"snapshot": snapshot, "files": {}}
        with zipfile.ZipFile(output, "w", zipfile.ZIP_DEFLATED) as archive:
            for name in sorted(names):
                relative = PurePosixPath(name)
                path = source / relative
                if relative.is_absolute() or ".." in relative.parts or relative.as_posix() != name:
                    raise ValueError(f"Invalid source path {name}")
                if path.resolve(strict=True) != path or not path.is_file():
                    raise ValueError(f"Expected a regular source file at {name}")
                data = path.read_bytes()
                manifest["files"][name] = {"sha256": sha256(data), "bytes": len(data)}
                archive.writestr(name, data)
            archive.writestr("source-cut.json", json.dumps(manifest, ensure_ascii=False, indent=2))
        output.flush()
        os.fsync(output.fileno())
        with zipfile.ZipFile(output, "r") as archive:
            for name, row in manifest["files"].items():
                data = archive.read(name)
                if len(data) != row["bytes"] or sha256(data) != row["sha256"]:
                    raise ValueError(f"Verification failed for {name}")
        output.seek(0)
        digest = hashlib.file_digest(output, "sha256").hexdigest()
    os.link(temporary, destination)
    directory = os.open(destination.parent, os.O_RDONLY)
    try:
        os.fsync(directory)
    finally:
        os.close(directory)
    print(json.dumps({"archiveSha256": digest, **manifest}, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    source, snapshot, temporary, destination, *names = sys.argv[1:]
    main(Path(source), snapshot, Path(temporary), Path(destination), names)
