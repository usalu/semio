from __future__ import annotations

import argparse
import hashlib
import json
import os
import stat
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



def assert_installation_path_budget(destination: Path, paths: list[str] | set[str]) -> None:
    target = destination.resolve()
    work = Path(str(target) + ".publishing")
    final = [target / path for path in paths]
    staged = [work / name for name in ("journal.json.pending", ".semio-installation")]
    staged.extend(work / side / path for side in ("new", "old") for path in paths)
    for path in final + staged:
        if len(str(path).encode("utf-16-le")) // 2 > 256:
            raise ValueError(f"Path exceeds 256 characters: {path}")


def inventory(root: Path, *, max_file: int = 100 * 1024**2, max_total: int | None = 1_000_000_000) -> dict:
    files = {}
    for folder, directories, names in os.walk(root, followlinks=False):
        base = Path(folder)
        if base == root and ".git" in directories:
            directories.remove(".git")
        for name in directories + names:
            file = base / name
            relative = file.relative_to(root).as_posix()
            facts = file.lstat()
            if stat.S_ISLNK(facts.st_mode):
                raise ValueError(f"Link in site tree: {relative}")
            if stat.S_ISDIR(facts.st_mode):
                continue
            if not stat.S_ISREG(facts.st_mode) or facts.st_nlink != 1:
                raise ValueError(f"Non-regular or hard-linked site file: {relative}")
            if facts.st_size > max_file:
                raise ValueError(f"Site file exceeds {max_file} bytes: {relative}")
            files[relative] = facts.st_size
    total = sum(files.values())
    if max_total is not None and total > max_total:
        raise ValueError(f"Site tree exceeds {max_total} bytes: {total}")
    return {"files": len(files), "bytes": total, "paths": files}

def protected_files(destination: Path) -> dict:
    return {name: digest(destination / name) for name in ("CNAME", "README.md", ".semio-export.json")}


def inspect(candidate: Path, destination: Path, verify: bool) -> dict:
    receipt = candidate / ".semio-site.json"
    assert receipt.is_file() and (destination / ".git").is_dir()
    original = destination / ".semio-export.json"
    previous_paths = set(json.loads(original.read_bytes())["current"])
    files = json.loads(receipt.read_bytes())["files"]
    managed = {row["path"]: row["sha256"] for row in files}
    assert not receipt.is_symlink()
    for row in files:
        assert managed_digest(candidate, row["path"]) == row["sha256"]
        assert (candidate / row["path"]).stat().st_size == row["bytes"]
        if row["bytes"] > 100_000_000:
            raise ValueError(f"Candidate file exceeds host budget: {row['path']}")
    assert len(managed) == len(files)
    protected = protected_files(destination)
    assert all(PurePosixPath(path).parts[0].lower() not in {"cname", "readme.md", ".git"} for path in managed)
    installed_receipt = destination / receipt.name
    installed_owned = {}
    if installed_receipt.exists():
        if installed_receipt.is_symlink() or not installed_receipt.is_file():
            raise ValueError("Invalid installed site receipt")
        installed = json.loads(installed_receipt.read_bytes())
        assert installed["version"] == 1
        installed_owned = {row["path"]: row["sha256"] for row in installed["files"]}
        assert len(installed_owned) == len(installed["files"])
    existing_owned = {path for path in installed_owned if managed_digest(destination, path) is not None}
    assert_installation_path_budget(destination, set(managed) | existing_owned | {receipt.name})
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
            if not verify and path not in installed_owned:
                if path.lower() == "r" or path.lower().startswith("r/"):
                    raise ValueError(f"Unowned immutable release path: {path}")
                if ":" in path or path.lower() == receipt.name:
                    raise ValueError(f"Invalid adoption path: {path}")
                status["adoptions"].append(f"{path}={current}")
        elif verify:
            raise ValueError(f"Installed file differs from the verified candidate: {path}")
        elif current is None:
            status["newFiles"] += 1
        elif path in installed_owned:
            if current != installed_owned[path]:
                raise ValueError(f"Owned site file changed: {path}")
        else:
            assert path in previous_paths, f"Current site lacks managed custody of {path}"
            if path.lower() == "r" or path.lower().startswith("r/"):
                raise ValueError(f"Unowned immutable release path: {path}")
            if ":" in path or path.lower() == receipt.name:
                raise ValueError(f"Invalid adoption path: {path}")
            status["adoptions"].append(f"{path}={current}")
    if not verify:
        tree = inventory(destination, max_total=None)
        if installed_receipt.is_file():
            status["candidatePathsNotOwned"] = sorted(set(managed) - set(installed_owned))
            status["unownedPaths"] = sorted(set(tree["paths"]) - set(installed_owned) - {receipt.name})
        projected = tree.pop("paths")
        projected.update({row["path"]: row["bytes"] for row in files})
        projected[receipt.name] = receipt.stat().st_size + projected.get(receipt.name, 0) + 1024
        projected_bytes = sum(projected.values())
        if projected_bytes > 1_000_000_000:
            raise ValueError(f"Projected site tree exceeds 1000000000 bytes: {projected_bytes}")
        status["projectedTreeEstimate"] = {"files": len(projected), "bytes": projected_bytes, "note": "Includes existing files promotion may remove and reserves both receipt sizes plus 1024 bytes; deployment selection is unconfirmed."}
    if verify:
        installed = json.loads((destination / receipt.name).read_bytes())
        assert installed["version"] == 1
        owned = {row["path"]: row for row in installed["files"]}
        assert len(owned) == len(installed["files"])
        missing_owned = sorted(set(managed) - set(owned))
        if missing_owned:
            raise ValueError(f"Installed candidate paths not owned: {missing_owned}")
        for path, row in owned.items():
            file = destination / path
            assert managed_digest(destination, path) == row["sha256"] and file.stat().st_size == row["bytes"]
        tree = inventory(destination)
        status["installedReceiptSha256"] = digest(destination / receipt.name)
        status["candidatePathsNotOwned"] = missing_owned
        status["retainedOwnedPaths"] = sorted(set(owned) - set(managed))
        status["unownedPaths"] = sorted(set(tree.pop("paths")) - set(owned) - {receipt.name})
        status["siteTree"] = tree
        status["retainedOldPaths"] = sorted(path for path in previous_paths - set(managed) if (destination / path).is_file())
    return status


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("candidate", type=Path)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--verify", action="store_true")
    args = parser.parse_args()
    print(json.dumps(inspect(args.candidate.resolve(), args.destination.resolve(), args.verify), indent=2, ensure_ascii=False))
