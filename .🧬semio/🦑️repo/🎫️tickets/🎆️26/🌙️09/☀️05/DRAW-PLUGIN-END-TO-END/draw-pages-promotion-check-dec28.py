from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath


def digest(path: Path) -> str:
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def managed_digest(destination: Path, relative: str) -> str | None:
    parts = PurePosixPath(relative)
    assert parts.as_posix() == relative and not parts.is_absolute() and ".." not in parts.parts
    assert parts.parts[0] != ".git"
    file = destination / relative
    assert not file.is_symlink() and file.resolve().is_relative_to(destination)
    return digest(file) if file.is_file() else None


def inspect(candidate: Path, destination: Path, verify: bool) -> dict:
    receipt = candidate / ".semio-site.json"
    assert receipt.is_file() and (destination / ".git").is_dir()
    original = destination / ".semio-export.json"
    previous_paths = set(json.loads(original.read_bytes())["current"])
    files = json.loads(receipt.read_bytes())["files"]
    managed = {row["path"]: row["sha256"] for row in files}
    assert len(managed) == len(files)
    protected = {name: digest(destination / name) for name in ("CNAME", "README.md", ".semio-export.json")}
    assert not set(protected).intersection(managed)
    status = {
        "receiptSha256": digest(receipt),
        "protected": protected,
        "managedFiles": len(managed),
        "adoptions": [],
        "unchanged": 0,
        "newFiles": 0,
    }
    for path, target in managed.items():
        current = managed_digest(destination, path)
        if current == target:
            status["unchanged"] += 1
        elif verify:
            raise ValueError(f"Installed file differs from the verified candidate: {path}")
        elif current is None:
            status["newFiles"] += 1
        else:
            assert path in previous_paths, f"Current site lacks managed custody of {path}"
            status["adoptions"].append(f"{path}={current}")
    if verify:
        assert digest(destination / receipt.name) == status["receiptSha256"]
        status["retainedOldPaths"] = sorted(path for path in previous_paths - set(managed) if (destination / path).is_file())
    return status


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("candidate", type=Path)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--verify", action="store_true")
    args = parser.parse_args()
    print(json.dumps(inspect(args.candidate.resolve(), args.destination.resolve(), args.verify), indent=2, ensure_ascii=False))
