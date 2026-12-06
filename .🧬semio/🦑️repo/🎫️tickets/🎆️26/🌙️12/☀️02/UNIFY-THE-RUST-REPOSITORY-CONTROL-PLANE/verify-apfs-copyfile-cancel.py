"""🛑 Verify copyfile recursive callback cancellation on a private APFS tree."""
import ctypes, json, os, tempfile
from pathlib import Path
root = Path(__file__).resolve().parent / "🗑️generated"
lib = ctypes.CDLL("/usr/lib/libSystem.B.dylib", use_errno=True)
lib.copyfile_state_alloc.restype = ctypes.c_void_p
lib.copyfile_state_set.argtypes = [ctypes.c_void_p, ctypes.c_uint32, ctypes.c_void_p]
lib.copyfile_state_free.argtypes = [ctypes.c_void_p]
lib.copyfile.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_void_p, ctypes.c_uint32]
callback_type = ctypes.CFUNCTYPE(ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_void_p, ctypes.c_char_p, ctypes.c_char_p, ctypes.c_void_p)
count = 0
@callback_type
def callback(what, stage, state, source, target, context):
    global count
    count += 1
    return 2 if count >= 12 else 0
with tempfile.TemporaryDirectory(prefix="apfs-cancel-", dir=root) as raw:
    source = Path(raw) / "source"; source.mkdir()
    for i in range(100): (source / f"{i:03}").write_text("data")
    target = Path(raw) / "target"
    state = lib.copyfile_state_alloc(); assert state
    try:
        assert lib.copyfile_state_set(state, 6, ctypes.cast(callback, ctypes.c_void_p)) == 0
        ctypes.set_errno(0)
        status = lib.copyfile(os.fsencode(source), os.fsencode(target), state, 15 | (1 << 15) | (1 << 17) | (1 << 18) | (1 << 19) | (1 << 24))
        result = {"status": status, "errno": ctypes.get_errno(), "callbacks": count, "partialEntries": len(list(target.iterdir())) if target.exists() else 0, "sourceEntries": len(list(source.iterdir()))}
        assert status == -1 and count == 12 and result["sourceEntries"] == 100
        (root / "routes/apfs-copyfile-cancel.json").write_text(json.dumps(result, indent=2)+"\n")
        print(json.dumps(result))
    finally: lib.copyfile_state_free(state)
