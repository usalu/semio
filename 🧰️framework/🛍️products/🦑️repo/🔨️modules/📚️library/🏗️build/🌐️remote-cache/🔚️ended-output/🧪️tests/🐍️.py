"""🐍️ Independent model of dropping ended output: encodes each case's action result by hand (protobuf fields 2, 4, 5 and 7) and decides from the case and the standard library's JSON parser whether the collection drops it. Reads the fixture from stdin, writes one value (base64) and verdict per case.
Das unabhängige Modell des Verwerfens beendeter Ausgabe."""
import base64
import hashlib
import json
import re
import sys

IDLE_SECONDS = 3600


def varint(number):
    out = bytearray()
    while number > 127:
        out.append(number & 127 | 128)
        number >>= 7
    out.append(number)
    return bytes(out)


def field(number, data):
    return varint(number << 3 | 2) + varint(len(data)) + data


def error_bytes(case, piece):
    error = piece if case["error"] == "piece" else case["error"]
    return (error if isinstance(error, str) else json.dumps(error, separators=(",", ":"))).encode()


def value(case, piece):
    out = b""
    if case.get("output"):
        content = b"built"
        digest = field(1, hashlib.sha256(content).hexdigest().encode()) + varint(2 << 3) + varint(len(content))
        out += field(2, field(1, b"out.bin") + field(2, digest))
    if "exitCode" in case:
        out += varint(4 << 3) + varint(case["exitCode"])
    if "extra" in case:
        out += field(5, case["extra"].encode())
    return out + field(7, error_bytes(case, piece))


def whole(number):
    return type(number) is int and number >= 0


def is_piece(data):
    try:
        row = json.loads(data.decode())
    except ValueError:
        return False
    if not isinstance(row, dict) or set(row) != {"version", "nonce", "index", "offset", "origin", "data", "last"}:
        return False
    return (type(row["version"]) is int and row["version"] == 1 and isinstance(row["nonce"], str) and re.fullmatch("[0-9a-f]{32}", row["nonce"]) is not None
            and whole(row["index"]) and whole(row["offset"]) and isinstance(row["origin"], str) and len(row["origin"]) > 0
            and isinstance(row["data"], str) and re.fullmatch("[A-Za-z0-9+/]*={0,2}", row["data"]) is not None and type(row["last"]) is bool)


def verdict(case, piece):
    alone = not case.get("output") and "extra" not in case and case.get("exitCode", 0) == 0
    idle = min(case["storedSeconds"], case["readSeconds"]) >= IDLE_SECONDS
    free = not (case.get("declared") or case.get("referenced") or case.get("claimed"))
    return "drop" if alone and idle and free and is_piece(error_bytes(case, piece)) else "keep"


fixture = json.load(sys.stdin)
json.dump([{"value": base64.b64encode(value(case, fixture["piece"])).decode(), "verdict": verdict(case, fixture["piece"])} for case in fixture["cases"]], sys.stdout)
