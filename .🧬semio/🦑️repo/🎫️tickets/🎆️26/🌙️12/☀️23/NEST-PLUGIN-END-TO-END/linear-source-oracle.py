from pathlib import Path
import hashlib
import json
import struct

u64 = lambda value: struct.pack(">Q", value)
f64 = lambda value: struct.pack(">d", 0.0 if value == 0.0 else value)

def identity(plan):
    data = b"semio.nest.linear.v2\0" + u64(len(plan["curve"]))
    data += b"".join(f64(value) for point in plan["curve"] for value in point)
    data += u64(len(plan["elements"]))
    for element in plan["elements"]:
        name = element["partId"].encode("utf-8")
        data += u64(len(name)) + name + struct.pack(">I", element["copy"])
        data += b"".join(f64(value) for point in (element["start"], element["end"]) for value in point)
        pin = element.get("pinnedDistance")
        data += b"\0" if pin is None else b"\1" + f64(pin)
    priority = ("Input", "LongestFirst", "ShortestFirst").index(plan["priority"])
    return "linear-v2:" + hashlib.sha256(data + f64(plan["gap"]) + bytes([priority])).hexdigest()

vectors = json.loads(Path(__file__).with_name("linear-source-vectors.json").read_text())
for vector in vectors:
    assert identity(vector["plan"]) == vector["source"]
print(f"{len(vectors)} independent SHA-256 vectors passed")
