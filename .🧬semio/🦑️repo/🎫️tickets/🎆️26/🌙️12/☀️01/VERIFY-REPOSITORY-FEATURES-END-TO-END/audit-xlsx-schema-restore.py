"""🧪 Exercise pinned schema restoration without a network dependency."""

import hashlib
from io import BytesIO
from pathlib import Path
import runpy
from tempfile import TemporaryDirectory
from unittest.mock import patch


ticket = Path(__file__).resolve().parent
load = runpy.run_path(str(ticket / "restore-xlsx-schema-inputs.py"))
fetch = load["fetch"]
original = b"pinned schema"
entry = {"path": "metadata/test.xsd", "url": "https://example.invalid/test.xsd", "sha256": hashlib.sha256(original).hexdigest()}
with TemporaryDirectory(dir=ticket / "🗑️generated", prefix="schema-restore-") as directory:
    root = Path(directory)
    fetch.__globals__["root"] = root
    path = root / entry["path"]
    with patch.dict(fetch.__globals__, {"urlopen": lambda *args, **kwargs: BytesIO(original)}):
        assert fetch(entry) == entry["path"]
        assert path.read_bytes() == original
        path.write_bytes(b"stale")
        assert fetch(entry) == entry["path"]
        assert path.read_bytes() == original
    with patch.dict(fetch.__globals__, {"urlopen": lambda *args, **kwargs: BytesIO(b"wrong response")}):
        assert fetch(entry) == entry["path"]
        path.write_bytes(b"stale")
        try:
            fetch(entry)
        except ValueError as error:
            assert "digest mismatch" in str(error)
        else:
            raise AssertionError("digest mismatch accepted")
    assert path.read_bytes() == b"stale"
    assert list(path.parent.iterdir()) == [path]

print("Verified exact cache reuse, stale replacement, and failed digest publication")
