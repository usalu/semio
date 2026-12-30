"""🔍️ Compares a staged Pages checkout against its retained verified release."""
import argparse
import hashlib
from pathlib import Path


def inventory(root):
    """🧾️ Lists only the static publication files and their bytes."""
    files = {}
    for entry in root.rglob("*"):
        path = entry.relative_to(root)
        if path.parts[0] == ".git":
            continue
        if entry.is_symlink():
            raise ValueError(f"Unexpected symlink in the publication: {path}")
        if entry.is_file():
            with entry.open("rb") as stream:
                files[path] = (entry.stat().st_size, hashlib.file_digest(stream, "sha256").hexdigest())
    return files


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("verified", type=Path)
    cli.add_argument("checkout", type=Path)
    args = cli.parse_args()
    for path in (args.verified, args.checkout):
        if not (path / "index.html").is_file() or not (path / ".nojekyll").is_file():
            cli.error(f"Missing static-site entry files in {path}")
    expected, actual = inventory(args.verified), inventory(args.checkout)
    different = sorted(path.as_posix() for path in expected.keys() | actual.keys() if expected.get(path) != actual.get(path))
    if different:
        raise SystemExit("Publication differs from the verified release: " + ", ".join(different[:30]))
    print(f"Verified {len(expected)} Pages files ({sum(size for size, _ in actual.values())} bytes).")
