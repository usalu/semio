"""📦 Stage a verified Staffage release while protecting unrelated and modified files."""

import argparse
import hashlib
import json
import shutil
from pathlib import Path


def files(root):
    return {p.relative_to(root) for p in root.rglob("*") if p.is_file() and p.name != ".semio-artifact.json"}


def digest(path):
    h = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            h.update(chunk)
    return h.digest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("previous", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    receipt = {Path(path): bytes.fromhex(value) for path, value in json.loads(args.previous.read_text()).items()} if args.previous.is_file() else None
    previous = set(receipt) if receipt is not None else files(args.previous)
    candidate = files(args.candidate)
    if not candidate:
        raise SystemExit("Candidate contains no files")
    conflicts = []
    current = set()
    for path in sorted(previous | candidate):
        destination = args.destination / path
        if destination.is_symlink() or not destination.resolve().is_relative_to(args.destination.resolve()):
            conflicts.append(str(path))
            continue
        if not destination.exists():
            continue
        if not destination.is_file():
            conflicts.append(str(path))
            continue
        existing = digest(destination)
        if path in candidate and existing == digest(args.candidate / path):
            current.add(path)
        elif path not in previous or existing != (receipt[path] if receipt is not None else digest(args.previous / path)):
            conflicts.append(str(path))
    if conflicts:
        raise SystemExit("Destination files differ from the previous artifact: " + ", ".join(conflicts))
    obsolete = previous - candidate
    print(f"Candidate: {len(candidate)} files; obsolete generated files: {len(obsolete)}; conflicts: 0")
    if not args.apply:
        return
    for path in sorted(candidate - current, key=lambda path: (path.suffix == ".html", path.name == "index.html", path)):
        target = args.destination / path
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(args.candidate / path, target)
    for path in sorted(obsolete):
        target = args.destination / path
        if target.exists():
            target.unlink()
    print("Candidate staged")


if __name__ == "__main__":
    main()
