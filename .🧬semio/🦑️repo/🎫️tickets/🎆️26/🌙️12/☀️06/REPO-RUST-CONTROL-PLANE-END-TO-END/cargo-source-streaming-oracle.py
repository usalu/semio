"""Reproduce the portable Cargo file stream digest with OpenSSL-backed hashlib."""

import hashlib
import json
import sys
from pathlib import Path, PurePosixPath

fixture = json.loads(Path(sys.argv[1]).read_text())
crate = PurePosixPath(fixture["crate"])
nested = [PurePosixPath(path) for path in fixture["nestedCrates"]]
files = {PurePosixPath(name): text.encode() for name, text in fixture["files"]}


def sha(data):
    return hashlib.sha256(data).hexdigest()


rows = {
    path.relative_to(crate).parts: body
    for path, body in files.items()
    if path.is_relative_to(crate)
    and not any(path.is_relative_to(child) for child in nested)
    and "target" not in path.relative_to(crate).parts
}
ordered = sorted(rows, key=lambda segments: tuple(part.encode("utf-16be") for part in segments))
names = ["/".join(segments) for segments in ordered]
framed = b"".join(
    (name + "\0" + sha(rows[segments]) + "\n").encode()
    for name, segments in zip(names, ordered)
)
assert names == fixture["order"]
assert sha(framed) == fixture["framedSha256"]
assert sha(files[PurePosixPath("Cargo.toml")]) == fixture["rootManifestSha256"]
