import hashlib
import json
import os
import sys
import tempfile
from pathlib import Path, PurePosixPath


def digest(data):
    return hashlib.sha256(data).hexdigest()


def physical(root, target):
    root = Path(root)
    if root.is_symlink() or not root.is_dir():
        raise ValueError("physical root required")
    path = PurePosixPath(target)
    if not target or path.is_absolute() or any(part in (".", "..") for part in target.split("/")) or "\\" in target:
        raise ValueError("relative target required")
    current = root
    for part in path.parts:
        current = current / part
        if current.is_symlink():
            raise ValueError("physical target required")
    if not current.is_file():
        raise ValueError("physical target required")
    return current


def read_site_patch(path, source_root):
    manifest_path = Path(path)
    if manifest_path.is_symlink() or not manifest_path.is_file():
        raise ValueError("physical manifest required")
    raw = manifest_path.read_bytes()
    spec = json.loads(raw)
    batch = isinstance(spec, dict) and set(spec) == {"version", "patches"} and spec["version"] == 2 and isinstance(spec["patches"], list) and bool(spec["patches"])
    rows = spec["patches"] if batch else [spec]
    rendered = {}
    for row in rows:
        required = {"path", "baseSha256", "resultSha256", "replacements"}
        if not batch:
            required.add("version")
        if not isinstance(row, dict) or set(row) != required or (not batch and row["version"] != 1) or not isinstance(row["path"], str) or not isinstance(row["replacements"], list) or not row["replacements"] or row["path"] in rendered:
            raise ValueError("invalid patch manifest")
        data = physical(source_root, row["path"]).read_bytes()
        if digest(data) != row["baseSha256"]:
            raise ValueError("base digest mismatch")
        for replacement in row["replacements"]:
            if not isinstance(replacement, dict) or set(replacement) != {"before", "after"} or not isinstance(replacement["before"], str) or not isinstance(replacement["after"], str) or not replacement["before"]:
                raise ValueError("invalid replacement")
            before, after = replacement["before"].encode(), replacement["after"].encode()
            if data.count(before) != 1:
                raise ValueError("replacement is not unique")
            data = data.replace(before, after, 1)
        if digest(data) != row["resultSha256"]:
            raise ValueError("result digest mismatch")
        rendered[row["path"]] = data
    common = {"path": str(manifest_path.resolve()), "sha256": digest(raw)}
    if batch:
        return {**common, "targets": {name: digest(data) for name, data in rendered.items()}}, rendered
    return {**common, "target": row["path"], "sourceSha256": digest(data)}, data



def main():
    if len(sys.argv) != 4:
        raise SystemExit("site-source-patch.py MANIFEST SOURCE_ROOT FROZEN_BUILD_ROOT")
    binding, rendered = read_site_patch(sys.argv[1], sys.argv[2])
    spec = json.loads(Path(sys.argv[1]).read_bytes())
    rows = spec["patches"] if spec["version"] == 2 else [spec]
    contents = rendered if spec["version"] == 2 else {binding["target"]: rendered}
    for row in rows:
        target = physical(sys.argv[3], row["path"])
        data = contents[row["path"]]
        if digest(target.read_bytes()) not in (row["baseSha256"], digest(data)):
            raise ValueError("frozen target digest mismatch")
    for row in rows:
        target = physical(sys.argv[3], row["path"])
        fd, name = tempfile.mkstemp(prefix=".site-patch-", dir=target.parent)
        try:
            with os.fdopen(fd, "wb") as output:
                output.write(contents[row["path"]])
            os.replace(name, target)
        finally:
            if os.path.exists(name):
                os.unlink(name)
    print(json.dumps(binding))


if __name__ == "__main__":
    main()
