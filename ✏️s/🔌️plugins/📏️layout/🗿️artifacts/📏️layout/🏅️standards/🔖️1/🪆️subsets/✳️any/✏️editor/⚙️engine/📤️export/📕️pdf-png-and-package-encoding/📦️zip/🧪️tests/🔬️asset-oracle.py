import hashlib
import io
import json
import pathlib
import struct
import sys
import zipfile
import zlib

members = [("document.json", b"{}"), ("preflight-report.json", b"[]"), ("package-manifest.json", b"{}")]
asset = b"hello"
digest = hashlib.sha256(asset).hexdigest()
members.append(("assets/" + digest, asset))
wire = bytearray()
directory = bytearray()
for name, data in members:
    name = name.encode("ascii")
    crc = zlib.crc32(data)
    offset = len(wire)
    wire += struct.pack("<IHHHHHIIIHH", 0x04034B50, 20, 8, 0, 0, 33, 0, 0, 0, len(name), 0) + name + data
    wire += struct.pack("<IIII", 0x08074B50, crc, len(data), len(data))
    directory += struct.pack("<IHHHHHHIIIHHHHHII", 0x02014B50, 20, 20, 8, 0, 0, 33, crc, len(data), len(data), len(name), 0, 0, 0, 0, 0, offset) + name
offset = len(wire)
wire += directory + struct.pack("<IHHHHIIH", 0x06054B50, 0, 0, len(members), len(members), len(directory), offset, 0)
with zipfile.ZipFile(io.BytesIO(wire)) as archive:
    assert archive.namelist() == [name for name, _ in members]
    for name, data in members:
        assert archive.read(name) == data
row = {"assetHex": asset.hex(), "sha256": digest, "crc32": zlib.crc32(asset), "size": len(asset), "zipHex": wire.hex()}
path = pathlib.Path(__file__).with_name("🧬️asset.json")
if "--write" in sys.argv:
    path.write_text(json.dumps(row, indent=2) + "\n")
else:
    assert json.loads(path.read_text()) == row
print("Python zipfile verified four stored members and the canonical fixture")
