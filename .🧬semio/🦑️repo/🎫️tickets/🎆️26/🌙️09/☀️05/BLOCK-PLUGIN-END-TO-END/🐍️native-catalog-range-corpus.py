"""🧪 Produce bounded stored-ZIP cases and check them with Python's independent ZIP reader."""
import io
import json
import struct
import zipfile
from pathlib import Path

root = Path(__file__).parent
fixture = json.loads((root / "🔣️native-catalog-range.json").read_text())
manifest = b'{"schema":"manifest","coordinate":-0.0,"objectKinds":[{"representations":[{"url":""},{"url":"semio-catalog:meshes/1.glb"}]}]}'
size = fixture["meshBytes"]
mesh = b"glTF" + struct.pack("<III", 2, size, size - 20) + b"JSON" + b" " * (size - 20)

class ForwardOnly(io.BytesIO):
    def seekable(self): return False
    def seek(self, *args): raise OSError("forward-only")

def archive(stream, comment=b""):
    with zipfile.ZipFile(stream, "w", compression=zipfile.ZIP_STORED) as output:
        output.writestr("catalog.json", manifest)
        output.writestr("meshes/1.glb", mesh)
        output.comment = comment
    return bytearray(stream.getvalue())

def unsigned_descriptors(signed):
    data = bytearray(signed)
    end = data.rindex(b"PK\x05\x06")
    central = struct.unpack_from("<I", data, end + 16)[0]
    count = struct.unpack_from("<H", data, end + 10)[0]
    headers, removals = [], []
    at = central
    for _ in range(count):
        assert data[at:at+4] == b"PK\x01\x02"
        compressed = struct.unpack_from("<I", data, at + 20)[0]
        name, extra, comment = struct.unpack_from("<HHH", data, at + 28)
        local = struct.unpack_from("<I", data, at + 42)[0]
        local_name, local_extra = struct.unpack_from("<HH", data, local + 26)
        descriptor_at = local + 30 + local_name + local_extra + compressed
        assert data[descriptor_at:descriptor_at+4] == b"PK\x07\x08"
        removals.append(descriptor_at); headers.append((at, local))
        at += 46 + name + extra + comment
    for position in reversed(removals): del data[position:position+4]
    shift = 4 * len(removals)
    for position, local in headers:
        struct.pack_into("<I", data, position - shift + 42, local - 4 * sum(item < local for item in removals))
    struct.pack_into("<I", data, end - shift + 16, central - shift)
    return data

plain = archive(io.BytesIO())
descriptor = archive(ForwardOnly())
unsigned = unsigned_descriptors(descriptor)
comment = archive(io.BytesIO(), b"catalog-comment")
local_name = bytearray(plain); local_name[30] ^= 1
central_crc = bytearray(plain); central = central_crc.index(b"PK\x01\x02"); central_crc[central + 16] ^= 1
descriptor_crc = bytearray(descriptor); at = descriptor_crc.index(b"PK\x07\x08"); descriptor_crc[at + 4] ^= 1
cases = {"stored": plain, "descriptor": descriptor, "unsigned-descriptor": unsigned, "comment": comment, "local-name": local_name, "central-crc": central_crc, "descriptor-crc": descriptor_crc}
for row in fixture["cases"]:
    data = cases[row["name"]]
    try:
        with zipfile.ZipFile(io.BytesIO(data)) as source:
            accepted = source.testzip() is None and source.namelist() == ["catalog.json", "meshes/1.glb"]
            if accepted: accepted = source.read("catalog.json") == manifest and source.read("meshes/1.glb") == mesh
    except (zipfile.BadZipFile, RuntimeError, EOFError):
        accepted = False
    assert accepted == row["python"], row["name"]
    print(f'{row["name"]}: python={accepted} strict_expected={row["strict"]}')
