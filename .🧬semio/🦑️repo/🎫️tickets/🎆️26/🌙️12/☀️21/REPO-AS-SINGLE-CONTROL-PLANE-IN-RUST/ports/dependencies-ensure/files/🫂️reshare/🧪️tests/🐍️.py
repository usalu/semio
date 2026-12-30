"""Independent oracle of ./🔣️.json, and the APFS private size of files (bytes no other file shares)."""
import ctypes, json, pathlib, sys


def content(spec):
    return None if spec is None else bytes((spec["seed"] * 31 + at * 7 + (at >> 8)) % 256 for at in range(spec["bytes"]))


def private(path):
    class Attributes(ctypes.Structure):
        _fields_ = [("count", ctypes.c_ushort), ("reserved", ctypes.c_ushort), ("common", ctypes.c_uint32), ("volume", ctypes.c_uint32), ("directory", ctypes.c_uint32), ("file", ctypes.c_uint32), ("fork", ctypes.c_uint32)]

    class Answer(ctypes.Structure):
        _pack_ = 1
        _fields_ = [("length", ctypes.c_uint32), ("size", ctypes.c_int64)]

    request, answer = Attributes(5, 0, 0, 0, 0, 0, 0x00000008), Answer()
    libc = ctypes.CDLL(None, use_errno=True)
    libc.sync()
    if libc.getattrlist(str(path).encode(), ctypes.byref(request), ctypes.byref(answer), ctypes.sizeof(answer), ctypes.c_uint32(0x00000001 | 0x00000020)):
        raise OSError(ctypes.get_errno(), path)
    return answer.size


if sys.argv[1:2] == ["measure"]:
    print(json.dumps([private(path) for path in sys.argv[2:]]))
else:
    for row in json.loads((pathlib.Path(__file__).parent / "🔣️.json").read_text())["files"]:
        donor, restored = content(row["donor"]), content(row["restored"])
        assert bool(restored) and donor == restored if row["shared"] else not (restored and donor == restored), row["path"]
    print("oracle agrees")
