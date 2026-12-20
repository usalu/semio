"""Check closed checkout fixtures with Python paths and OpenSSL-backed SHA-256."""

import hashlib
import json
from pathlib import Path, PurePosixPath


def main():
    cases = json.loads(Path(__file__).with_suffix(".json").read_text(encoding="utf-8"))
    digest = hashlib.sha256(b"body").digest()
    for row in cases:
        paths = {PurePosixPath(path) for path in row["rows"]}
        found = {PurePosixPath(path): val.encode() for path, val in row["entries"].items()}
        expected = (not row.get("link") and len(paths) == len(row["rows"])
                    and paths == found.keys()
                    and all(not paths.intersection(path.parents) for path in paths)
                    and all(hashlib.sha256(body).digest() == digest for body in found.values()))
        assert expected == row["accepted"], row
    print(f"{len(cases)} closed checkout cases passed")


if __name__ == "__main__":
    main()
