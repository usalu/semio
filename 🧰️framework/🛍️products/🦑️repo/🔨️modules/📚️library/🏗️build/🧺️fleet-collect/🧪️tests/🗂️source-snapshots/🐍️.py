"""🐍️ Second implementation: which cuts the class `source-snapshots` removes and why the others stay, and the private bytes of files through `getattrlist` by ctypes."""
import ctypes, json, os, sys


def lanes(rows, age, newest):
    young = {row["name"] for row in sorted(rows, key=lambda row: row["ageHours"])[:newest]}
    answer = {}
    for row in rows:
        state = row.get("state")
        if state in ("lease", "open"):
            answer[row["name"]] = {"lease": "cut-lease", "open": "cut-in-use"}[state]
        elif row["name"] in young or row["ageHours"] < age:
            answer[row["name"]] = "cut-newest" if row["name"] in young else "cut-young"
        else:
            answer[row["name"]] = {"mount": "cut-mount", "reader": "cut-reader"}.get(state, "gone")
    return answer


def cuts(rows, age, newest):
    ordered = sorted(rows, key=lambda row: (0 if row.get("state") == "no-receipt" else 1, -row["ageHours"]))
    young = {row["name"] for row in ordered[len(ordered) - newest:]}
    count, answer = len(ordered), {}
    outer = {"open": "cut-in-use", "mount": "cut-mount", "no-receipt": "cut-unknown"}
    for row in ordered:
        state = row.get("state")
        if state in outer:
            answer[row["name"]] = outer[state]
        elif row["ageHours"] < age:
            answer[row["name"]] = "cut-young"
        elif state == "lease":
            answer[row["name"]] = "cut-lease"
        elif row["name"] in young or count <= newest:
            answer[row["name"]] = "cut-newest"
        else:
            count -= 1
            answer[row["name"]] = "gone"
    return answer


class AttrList(ctypes.Structure):
    _fields_ = [("count", ctypes.c_uint16), ("reserved", ctypes.c_uint16), ("common", ctypes.c_uint32), ("volume", ctypes.c_uint32), ("directory", ctypes.c_uint32), ("file", ctypes.c_uint32), ("fork", ctypes.c_uint32)]


def private(path):
    system = ctypes.CDLL("libSystem.B.dylib")
    wanted, out = AttrList(5, 0, 0, 0, 0, 0, 0x8), ctypes.create_string_buffer(16)
    code = system.getattrlist(os.fsencode(path), ctypes.byref(wanted), out, ctypes.c_size_t(16), ctypes.c_uint32(0x21))
    return int.from_bytes(out.raw[4:12], "little", signed=True) if code == 0 else None


request = json.load(sys.stdin)
if sys.argv[1:] == ["private"]:
    os.sync()
    print(json.dumps([private(path) for path in request]))
else:
    age, newest = request["ageLimitHours"], request["newest"]
    print(json.dumps({"s": lanes(request["lanes"], age, newest), "c": cuts(request["cuts"], age, newest)}))
