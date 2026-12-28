import hashlib
import json
import os
import runpy
import sys
from pathlib import Path


def baseline(checkout):
    host = (checkout / "CNAME").read_text(encoding="utf-8").strip()
    if host != "process.semio-tech.com" or not (checkout / ".git").exists():
        raise ValueError("Expected the existing Process Pages checkout")
    if (checkout / ".static-site.json").exists():
        raise ValueError("Use the existing site publication receipt")
    known = runpy.run_path(str(Path(__file__).with_name("🧪️pages-publish.py")))["PREVIOUS_RELEASE"]
    root_marker = checkout / ".nojekyll"
    if root_marker.is_symlink() or root_marker.read_bytes():
        raise ValueError("Expected an empty Pages marker")
    files = []
    for name in sorted(known | {".nojekyll"}):
        root = checkout / name
        if not root.exists() and not root.is_symlink():
            continue
        paths = root.rglob("*") if root.is_dir() and not root.is_symlink() else [root]
        for path in paths:
            if path.is_symlink():
                raise ValueError(f"Unexpected symlink in the previous release {path}")
            if path.is_dir():
                continue
            if not path.is_file():
                raise ValueError(f"Expected a regular release file {path}")
            with path.open("rb") as source:
                digest = hashlib.file_digest(source, "sha256").hexdigest()
                size = os.fstat(source.fileno()).st_size
            files.append({"path": path.relative_to(checkout).as_posix(), "bytes": size, "sha256": digest})
    files.sort(key=lambda row: row["path"])
    if not any(row["path"] == "index.html" for row in files):
        raise ValueError("Missing previous Process entry")
    return {"version": 1, "host": host, "files": files}


if __name__ == "__main__":
    checkout, output = (Path(arg).resolve() for arg in sys.argv[1:])
    receipt = baseline(checkout)
    with output.open("x", encoding="utf-8") as file:
        json.dump(receipt, file, ensure_ascii=False, indent=2)
        file.write("\n")
    print(f"Measured {len(receipt['files'])} known previous publication files")
