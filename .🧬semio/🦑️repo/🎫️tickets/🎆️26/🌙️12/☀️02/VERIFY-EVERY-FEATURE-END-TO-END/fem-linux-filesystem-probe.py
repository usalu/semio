import ctypes
import os
import pathlib
import tempfile
import time

root = pathlib.Path("/mnt/semio-check/.cache")
stat = os.statvfs(root)
available = stat.f_bavail * stat.f_frsize
with tempfile.TemporaryDirectory(prefix="fem-filesystem-probe-", dir=root) as owned:
    base = pathlib.Path(owned)
    lower = base / "probe"
    upper = base / "Probe"
    with lower.open("xb") as target:
        target.write(b"lower")
    with upper.open("xb") as target:
        target.write(b"upper")
    assert lower.read_bytes() == b"lower" and upper.read_bytes() == b"upper"
    for name in ("left", "right"):
        entry = base / name
        entry.mkdir()
        (entry / "payload").write_text(name, encoding="utf-8")
    libc = ctypes.CDLL(None, use_errno=True)
    exchange = libc.renameat2
    exchange.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_int, ctypes.c_char_p, ctypes.c_uint]
    exchange.restype = ctypes.c_int
    started = time.monotonic()
    if exchange(-100, os.fsencode(base / "left"), -100, os.fsencode(base / "right"), 2) != 0:
        code = ctypes.get_errno()
        raise OSError(code, os.strerror(code))
    elapsed = time.monotonic() - started
    assert (base / "left" / "payload").read_text(encoding="utf-8") == "right"
    assert (base / "right" / "payload").read_text(encoding="utf-8") == "left"

print(f"case-sensitive paths and atomic directory exchange passed; {available} bytes free; swap {elapsed:.3f}s")
