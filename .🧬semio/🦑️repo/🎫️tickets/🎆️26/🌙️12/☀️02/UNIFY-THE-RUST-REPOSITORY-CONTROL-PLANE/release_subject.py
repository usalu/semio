"""Identify the executable and source receipt used by a verification run."""
from hashlib import sha256
import json
import os
import re


def identify(executable):
    if executable.is_symlink() or not executable.is_file():
        raise ValueError("Physical executable required")
    with executable.open("rb") as stream:
        digest = sha256()
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
        binary_digest = digest.hexdigest()
        size = os.fstat(stream.fileno()).st_size
    receipt = executable.with_name("release-source.json")
    if receipt.is_symlink():
        raise ValueError("Physical release source receipt required")
    if not receipt.exists():
        return {"binaryDigest": binary_digest, "receiptDigest": None, "sourceDigest": None}
    document = receipt.read_bytes()
    facts = json.loads(document.decode("utf-8"))
    if facts["binary"] != {"name": executable.name, "sha256": binary_digest, "bytes": size}:
        raise ValueError("Release receipt does not identify the tested executable")
    if not re.fullmatch(r"[a-f0-9]{64}", facts["source"]):
        raise ValueError("Source digest required in release receipt")
    return {"binaryDigest": binary_digest, "receiptDigest": sha256(document).hexdigest(),
            "sourceDigest": facts["source"]}
