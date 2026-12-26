import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath


def verify_release(root, receipt_path=None):
    """🔎️ Compare installed bytes with the canonical Pages publisher receipt."""
    root = root.resolve(strict=True)
    receipt_path = receipt_path or root / ".semio-site.json"
    receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
    if receipt["version"] != 1:
        raise ValueError("Unexpected Pages ownership receipt version")

    seen = set()
    total = 0
    protected = {".git", "cname", "readme.md", ".semio-site.json"}
    for record in receipt["files"]:
        path = record["path"]
        relative = PurePosixPath(path)
        if (
            not relative.parts
            or relative.is_absolute()
            or relative.as_posix() != path
            or ".." in relative.parts
            or relative.parts[0].lower() in protected
            or any(character in path for character in ("\\", ":"))
            or path in seen
        ):
            raise ValueError(f"Unexpected Pages receipt path {path!r}")

        file = root.joinpath(*relative.parts)
        if not file.is_file() or file.resolve(strict=True) != file:
            raise ValueError(f"Missing or redirected Pages file {path!r}")

        with file.open("rb") as stream:
            actual_digest = hashlib.file_digest(stream, "sha256").hexdigest()
        actual_size = file.stat().st_size
        if actual_size != record["bytes"] or actual_digest != record["sha256"]:
            raise ValueError(f"Pages file differs from its receipt {path!r}")
        seen.add(path)
        total += actual_size

    required = {".nojekyll", "index.html", "404.html"}
    if not required <= seen:
        raise ValueError(f"Missing Pages entry files {sorted(required - seen)}")
    return {"files": len(seen), "bytes": total}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Verify an installed shooting Pages package")
    parser.add_argument("site", type=Path)
    parser.add_argument("--receipt", type=Path, help="Compare with the staged package receipt")
    options = parser.parse_args()
    print(json.dumps(verify_release(options.site, options.receipt), sort_keys=True))
