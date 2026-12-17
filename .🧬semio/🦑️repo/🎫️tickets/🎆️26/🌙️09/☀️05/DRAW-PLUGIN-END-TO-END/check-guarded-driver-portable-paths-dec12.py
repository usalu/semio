"""🔤 Verify fixture expectations against an independent portable filesystem oracle."""

import json
import ntpath
import unicodedata
from pathlib import Path, PurePosixPath


def canonical(path):
    """🧩 Return the case and normalization key of a path on shared checkouts."""
    return unicodedata.normalize("NFC", path).casefold()


fixture = Path(__file__).with_name("guarded-driver-portable-paths-dec12.json")
for case in json.loads(fixture.read_text()):
    paths = [PurePosixPath(path) for path in case["paths"]]
    trees = {}
    values = {canonical(path.as_posix()) for path in paths}
    for path in paths:
        for parent in path.parents:
            if parent == PurePosixPath("."):
                continue
            trees.setdefault(canonical(parent.as_posix()), set()).add(parent)
    safe = (len(values) == len(paths) and values.isdisjoint(trees)
            and all(len(variants) == 1 for variants in trees.values())
            and not any(ntpath.isreserved(part) for path in paths for part in path.parts))
    assert safe == case["accepted"], case
print("Six portable path cases agree with the independent filesystem oracle")
