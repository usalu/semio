"""🧾 Check the neutral full-site seal through Python's hashlib."""
import hashlib
import json
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("static-site-seal-vectors.json").read_text())
rows = sorted([path, len(content.encode()), hashlib.sha256(content.encode()).hexdigest()] for path, content in fixture["entries"])
manifest = json.dumps(rows, separators=(",", ":"), ensure_ascii=False).encode()
actual = hashlib.sha256(manifest).hexdigest()
assert actual == fixture["expected"], actual
print(actual)

import os
import stat
import tempfile
import time

def stat_custody(paths):
    return [(metadata.st_dev, metadata.st_ino, metadata.st_ctime_ns)
            for metadata in [path.lstat() for path in paths]]

for mode, retained in fixture["custody"]:
    with tempfile.TemporaryDirectory(dir=Path(__file__).with_name("🗑️generated")) as directory:
        root = Path(directory)
        file, extra = root / "index.html", root / "other.html"
        file.write_bytes(b"one")
        initial = stat_custody([root, file])
        with file.open("rb") as stream:
            initial_digest = hashlib.file_digest(stream, "sha256").digest()
        time.sleep(0.030)
        if mode == "restored-content":
            file.write_bytes(b"two")
            file.write_bytes(b"one")
        elif mode == "identical-replacement":
            extra.write_bytes(b"one")
            os.replace(extra, file)
        elif mode == "transient-extra":
            extra.write_bytes(b"transient")
            extra.unlink()
        assert list(root.iterdir()) == [file], mode
        with file.open("rb") as stream:
            assert hashlib.file_digest(stream, "sha256").digest() == initial_digest, mode
        assert (stat_custody([root, file]) == initial) == retained, mode

print(f'{len(fixture["custody"])} physical custody cases matched')

if os.name != "nt":
    with tempfile.TemporaryDirectory(dir=Path(__file__).with_name("🗑️generated")) as directory:
        root = Path(directory)
        original, alias = root / "receipt.json", root / "alias.json"
        original.write_text(fixture["expected"])
        alias.symlink_to(original.name)
        assert alias.read_bytes() == original.read_bytes()
        assert stat.S_ISREG(original.lstat().st_mode) and not stat.S_ISREG(alias.lstat().st_mode)
    print("Physical receipt and equal-content alias distinguished")
