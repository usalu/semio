"""📦️ Deliver a validated Nest site with Python's standard library."""
from pathlib import Path
import hashlib
import json
import os
import shutil
import sys
import tempfile

REQUIRED = ("index.html", "404.html", "2d/index.html", "3d/index.html", "2d/🔌️plugin-modules/🪺️nest/🧾️receipt.json", "3d/🔌️plugin-modules/🪺️nest/🧾️receipt.json")
PROTECTED = {".git", "README.md"}


def inventory(root, protected=False):
    files, directories = set(), set()
    def visit(directory):
        for item in directory.iterdir():
            relative = item.relative_to(root)
            if item.is_symlink():
                raise ValueError(f"Symlink refused: {item}")
            if protected and relative.parts[0] in PROTECTED:
                continue
            if item.is_dir():
                directories.add(relative)
                visit(item)
            elif item.is_file():
                files.add(relative)
            else:
                raise ValueError(f"Unsupported file: {item}")
    visit(root)
    return files, directories


def digest(path):
    value = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            value.update(chunk)
    return value.digest()


def file_hashes(root, protect=False):
    if root.is_symlink():
        raise ValueError(f"Symlink root refused: {root}")
    files, _ = inventory(root, protected=protect)
    return {path.as_posix(): digest(root / path).hex() for path in files}


def deliver(stage, target, mounted=None, baseline=None):
    if stage.is_symlink() or target.is_symlink():
        raise ValueError("Symlink roots refused")
    stage, target = stage.resolve(strict=True), target.resolve(strict=True)
    if not stage.is_dir() or not target.is_dir() or stage == target or stage in target.parents or target in stage.parents:
        raise ValueError("Stage and destination must be separate directories")
    if (target / ".git").is_symlink() or not (target / ".git").is_dir() or (stage / ".git").exists() or (stage / ".git").is_symlink():
        raise ValueError("Invalid repository or stage")
    files, directories = inventory(stage)
    inventory(target, protected=True)
    if any(Path(name) not in files or (stage / name).stat().st_size == 0 for name in REQUIRED):
        raise ValueError("Missing release payload")
    if Path(".nojekyll") not in files or Path("CNAME") not in files or (stage / "CNAME").read_bytes().rstrip(b"\n") != b"nest.semio-tech.com":
        raise ValueError("Invalid Pages configuration")
    files = {path for path in files if path.parts[0] not in PROTECTED}
    directories = {path for path in directories if path.parts[0] not in PROTECTED}
    generated = Path(__file__).resolve().parents[1] / "🗑️generated"
    generated.mkdir(exist_ok=True)
    generated = generated.resolve()
    if generated == stage or generated == target or stage in generated.parents or target in generated.parents:
        raise ValueError("Scratch must be outside stage and destination")
    if generated.stat().st_dev != target.stat().st_dev:
        raise ValueError("Destination and ticket scratch must share a filesystem")
    scratch = Path(tempfile.mkdtemp(dir=generated))
    cleanup = True
    try:
        snapshot, backup = scratch / "snapshot", scratch / "backup"
        snapshot.mkdir()
        backup.mkdir()
        for path in sorted(directories, key=lambda p: len(p.parts)):
            (snapshot / path).mkdir(parents=True, exist_ok=True)
        for path in files:
            (snapshot / path).parent.mkdir(parents=True, exist_ok=True)
            with (stage / path).open("rb") as source, (snapshot / path).open("wb") as destination:
                shutil.copyfileobj(source, destination)
            shutil.copystat(stage / path, snapshot / path)
        for path in sorted(directories, key=lambda p: len(p.parts), reverse=True):
            shutil.copystat(stage / path, snapshot / path)
        hashes = {path: digest(snapshot / path) for path in files}
        if mounted is not None and {path.as_posix(): value.hex() for path, value in hashes.items()} != mounted:
            raise ValueError("Mounted release bytes differ from the staged snapshot")
        if baseline is not None and file_hashes(target, protect=True) != baseline:
            raise ValueError("Pages checkout bytes differ from the accepted install baseline")
        inventory(target, protected=True)
        old = sorted(item.name for item in target.iterdir() if item.name not in PROTECTED)
        new = sorted(item.name for item in snapshot.iterdir())
        saved, installed = [], []
        try:
            for name in old:
                os.replace(target / name, backup / name)
                saved.append(name)
            for name in new:
                os.replace(snapshot / name, target / name)
                installed.append(name)
            actual_files, actual_dirs = inventory(target, protected=True)
            if actual_files != files or actual_dirs != directories or any(digest(target / path) != hashes[path] for path in files):
                raise OSError("Destination differs from staged snapshot")
        except BaseException:
            try:
                for name in reversed(installed):
                    os.replace(target / name, snapshot / name)
                for name in reversed(saved):
                    os.replace(backup / name, target / name)
            except BaseException as error:
                cleanup = False
                raise OSError(f"Rollback failed; retained recovery files at {scratch}: {error}") from error
            raise
    finally:
        if cleanup:
            shutil.rmtree(scratch)


def main():
    if len(sys.argv) not in (3, 5):
        print("Usage: deliver.py STAGED_SITE PAGES_CHECKOUT [MOUNT_PROOF PAGES_BASELINE]", file=sys.stderr)
        return 2
    try:
        verified = [json.loads(Path(path).read_text(encoding="utf-8")) for path in sys.argv[3:]]
        evidence = (verified[0]["files"], verified[1]) if verified else ()
        deliver(Path(sys.argv[1]), Path(sys.argv[2]), *evidence)
    except (OSError, ValueError, KeyError) as error:
        print(error, file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
