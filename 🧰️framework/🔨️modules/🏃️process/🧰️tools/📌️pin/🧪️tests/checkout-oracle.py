"""🗂️ Verify checkout identity with physical directory identities and SQLite fixture decoding."""
import json
import os
import sqlite3
import sys
import tempfile
from pathlib import Path

fixture = Path(__file__).with_name("checkout.json").read_text()
with sqlite3.connect(":memory:") as db:
    first, second, original, replacement = db.execute(
        "SELECT json_extract(?1,'$.first'), json_extract(?1,'$.second'), "
        "json_extract(?1,'$.original'), json_extract(?1,'$.replacement')", (fixture,)
    ).fetchone()
original, replacement = json.loads(original), json.loads(replacement)
with tempfile.TemporaryDirectory(dir=sys.argv[1]) as temp:
    root = Path(temp)
    live, staged = root / "current", root / "staged"
    for path, values in ((live, original), (staged, replacement)):
        path.mkdir()
        for name, value in zip((first, second), values):
            (path / name).write_text(value)
    identity = live.stat()
    handle = os.open(live, os.O_DIRECTORY) if os.open in os.supports_dir_fd and hasattr(os, "O_DIRECTORY") else None
    try:
        def observed(name):
            if handle is None:
                selected, = [path for path in root.iterdir() if os.path.samestat(path.stat(), identity)]
                return (selected / name).read_text()
            with os.fdopen(os.open(name, os.O_RDONLY, dir_fd=handle)) as source:
                return source.read()

        assert observed(first) == original[0]
        live.rename(root / "previous")
        staged.rename(live)
        assert observed(second) == original[1]
        assert (live / second).read_text() == replacement[1]
    finally:
        if handle is not None:
            os.close(handle)
print("old and fresh checkout values verified")
