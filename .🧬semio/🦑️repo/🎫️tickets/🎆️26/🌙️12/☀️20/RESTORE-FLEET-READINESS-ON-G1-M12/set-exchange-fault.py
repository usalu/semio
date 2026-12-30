"""🧪 Exercise a failed undo placement after a successful macOS file exchange."""

import ctypes
import os
from pathlib import Path
import tempfile

GENERATED = Path(__file__).parent / "🗑️generated"


def exchange(first, second):
    """🔀 Use the same native exchange mode as the Rust change-set implementation."""
    call = ctypes.CDLL(None, use_errno=True).renamex_np
    call.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_uint]
    call.restype = ctypes.c_int
    if call(os.fsencode(first), os.fsencode(second), 2) != 0:
        error = ctypes.get_errno()
        raise OSError(error, os.strerror(error))


def replay(root):
    """🧷 Reproduce the exact exchange, undo-placement failure and cleanup order."""
    target = root / "file"
    staged = root / ".file.set-1"
    undo = root / "undo" / "0"
    undo.mkdir(parents=True)
    (undo / "occupied").write_text("unrelated directory")
    target.write_bytes(b"old local bytes")
    staged.write_bytes(b"peer bytes")
    exchange(staged, target)
    try:
        staged.rename(undo)
    except OSError as error:
        assert target.read_bytes() == b"peer bytes"
        assert staged.read_bytes() == b"old local bytes"
        staged.unlink()
        assert target.read_bytes() == b"peer bytes"
        assert not staged.exists()
        assert (undo / "occupied").is_file()
        return error.errno
    raise AssertionError("fault fixture did not produce the expected OS refusal")


def main():
    """📋 Report the observed local-byte loss within the disposable oracle."""
    with tempfile.TemporaryDirectory(prefix="sx-", dir=GENERATED) as name:
        error = replay(Path(name))
        print(f"successful exchange followed by undo rename errno {error}; cleanup removed the prior local bytes")


if __name__ == "__main__":
    main()
