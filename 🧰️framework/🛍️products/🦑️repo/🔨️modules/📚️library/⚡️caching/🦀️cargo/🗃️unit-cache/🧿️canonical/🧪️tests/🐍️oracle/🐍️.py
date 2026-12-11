"""Independent reading, in Python's standard library only, of the crate hash (SVH) a .rmeta file carries. usage: python3 -I oracle.py <file.rmeta>... (JSON object file -> hash or null on standard output)."""
import json
import re
import struct
import sys

TRIPLE = re.compile(r"^[A-Za-z0-9_.]+(?:-[A-Za-z0-9_.]+){1,4}$")


def crate_hash(data):
    if data[:7] != b"rust\x00\x00\x00" or len(data) < 16:
        return None
    (root,) = struct.unpack_from("<Q", data, 8)
    if root < 16 or root + 2 > len(data) or data[root] != 0:
        return None
    length = data[root + 1]
    if length == 0 or length >= 0x80:
        return None
    start = root + 2
    end = start + length
    if end + 17 > len(data) or data[end] != 193:
        return None
    if not TRIPLE.match(data[start:end].decode("latin1")):
        return None
    return int.from_bytes(data[end + 1 : end + 17], "little").to_bytes(16, "big").hex()


print(json.dumps({path: crate_hash(open(path, "rb").read()) for path in sys.argv[1:]}))
