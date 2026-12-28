import json
import shutil
import sys
from pathlib import Path, PurePosixPath


SITE_CONFIGURATION = {".git", ".github", ".nojekyll", "CNAME", "LICENSE.md", "README.md"}
INTERNAL_RECEIPT = ".semio-artifact.json"


def copy_file(source, destination):
    if source.is_symlink() or not source.is_file():
        raise ValueError(f"Expected a regular file at {source}")
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, destination)


def release_files(source):
    raw = (source / INTERNAL_RECEIPT).read_bytes()
    receipt = json.loads(raw)
    if receipt["version"] != 1 or receipt["owner"] != "os-dev:process3d:react":
        raise ValueError("Expected the static Process React artifact receipt")
    files = set()
    for name in receipt["files"]:
        path = PurePosixPath(name)
        if not path.parts or path.is_absolute() or path.as_posix() != name or ".." in path.parts or "\\" in name or ":" in name:
            raise ValueError(f"Invalid release path {name!r}")
        if path.parts[0] in SITE_CONFIGURATION:
            continue
        if INTERNAL_RECEIPT in path.parts:
            continue
        file = source / path
        if file.resolve(strict=True) != file:
            raise ValueError(f"Release path follows a symlink {name!r}")
        if name in files:
            raise ValueError(f"Duplicate release path {name!r}")
        files.add(name)
    if "index.html" not in files:
        raise ValueError("Required Process entry index.html is missing from the receipt")
    return raw, sorted(files)


def stage(source, pages, output):
    raw, files = release_files(source)
    output.mkdir()
    try:
        for name in files:
            copy_file(source / name, output / name)
        for name in SITE_CONFIGURATION - {".git", ".github"}:
            copy_file(pages / name, output / name)
        notice = "THIRD-PARTY-NOTICES.txt"
        if notice not in files and (pages / notice).is_file():
            copy_file(pages / notice, output / notice)
        if "404.html" not in files:
            copy_file(output / "index.html", output / "404.html")
        if (source / INTERNAL_RECEIPT).read_bytes() != raw:
            raise ValueError("The release receipt moved during staging")
    except BaseException:
        shutil.rmtree(output)
        raise
    print(f"Staged {len(files)} receipted Process files in {output}")


source, pages, output = (Path(arg).resolve() for arg in sys.argv[1:])
stage(source, pages, output)
