"""Verify the native regular-file snapshot observations with independent OS metadata."""
import json
import os
from pathlib import Path
import stat
import subprocess
import sys
import tempfile

actor, scratch = sys.argv[1:]
here = Path(__file__).parent
fixture = json.loads((here / "materialized.json").read_text())
protocol = json.loads((here.parent / "materialized.json").read_text())["definitions"]["Protocol"]["const"]
with tempfile.TemporaryDirectory(dir=scratch) as area:
    root = Path(area)
    (root / "sub").mkdir()
    (root / "dir").mkdir()
    for name in ("a", "sub/b", "empty"):
        (root / name).write_bytes(b"" if name == "empty" else b"abc")
        (root / name).chmod(0o644)
    try:
        (root / "link").symlink_to("a")
    except OSError:
        if os.name != "nt":
            raise
    def present(path, size, execute):
        try:
            s = (root / path).lstat()
        except FileNotFoundError:
            return False
        return stat.S_ISREG(s.st_mode) and size == s.st_size and execute == (os.name != "nt" and bool(s.st_mode & 0o111))
    def request(rows):
        return subprocess.run([actor, protocol["argument"]], input=json.dumps(dict(version=1, root=str(root), rows=rows)), text=True, capture_output=True, timeout=30)
    rows = fixture["rows"]
    for copies in (1, protocol["maximumFiles"] // len(rows)):
        batch = rows * copies
        missing = [i for i, row in enumerate(batch) if not present(*row)]
        if copies == 1:
            assert missing == fixture["missingWindows" if os.name=="nt" else "missingUnix"]
        result = request(batch)
        assert result.returncode == 0, (result.returncode, result.stderr[:300])
        assert json.loads(result.stdout) == dict(version=1,checked=len(batch),missing=missing)
    for path in ("../a", "/a", "a//b", "a/./b"):
        result = request([[path, 3, False]])
        assert result.returncode != 0 and not result.stdout
    print("Physical metadata, ordered batch parity, and four invalid paths passed")
