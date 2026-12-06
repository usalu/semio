#!/usr/bin/env python3
"""🧪 Verify stale log preservation using the system gzip implementation."""
import importlib.util
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

sys.dont_write_bytecode = True
root = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("retention", root / "stale-log-compress.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
generated = root / "🗑️generated"
with tempfile.TemporaryDirectory(prefix="retention-test-", dir=generated) as name:
    fixture = Path(name)
    old = time.time() - 49 * 3600
    data = b"fixture-only log record\n" * 1024
    candidate = fixture / "old.log"
    candidate.write_bytes(data)
    os.chmod(candidate, 0o640)
    os.utime(candidate, (old, old))
    for filename in ("current.log", "hub-old.log", "presence-live-hub.log", "sourcing-old.log", "old.rs"):
        (fixture / filename).write_bytes(data)
        os.utime(fixture / filename, (old, old))
    (fixture / "current.log").touch()
    tiny = fixture / "tiny.log"
    tiny.write_bytes(b"fixture-only\n" * 32)
    os.utime(tiny, (old, old))
    if hasattr(os, "statvfs"):
        assert tiny not in module.candidates(fixture)
        assert not module.compress(tiny, time.monotonic() + 10)
    assert candidate in module.candidates(fixture)
    historical = fixture / "hub-old.log"
    assert historical not in module.candidates(fixture)
    assert module.candidates(fixture, {"hub-old.log", "presence-live-hub.log"}) == [historical]
    assert not module.compress(fixture / "current.log", time.monotonic() + 10)
    with candidate.open("rb"):
        assert not module.closed(candidate)
        assert not module.compress(candidate, time.monotonic() + 10)
    assert module.closed(candidate)
    with patch.object(module.shutil, "disk_usage", return_value=SimpleNamespace(free=0)):
        assert not module.compress(candidate, time.monotonic() + 10)
    with patch.object(module.shutil, "disk_usage", return_value=SimpleNamespace(free=13 * module.GIB)):
        assert module.compress(candidate, time.monotonic() + 10)
    archive = candidate.with_name(candidate.name + ".gz")
    result = subprocess.run([shutil.which("gzip"), "-dc", str(archive)], capture_output=True, check=True)
    assert result.stdout == data and not candidate.exists()
    assert archive.stat().st_mode & 0o777 == 0o640
    assert abs(archive.stat().st_mtime - old) < 0.001
    candidate.write_bytes(data)
    os.utime(candidate, (old, old))
    assert candidate not in module.candidates(fixture)
    assert not module.compress(candidate, time.monotonic() - 1)
print("PASS: selection, open-file refusal, hard-watermark scratch bounds, gzip interoperability, mode, mtime, archive collision and deadline")
