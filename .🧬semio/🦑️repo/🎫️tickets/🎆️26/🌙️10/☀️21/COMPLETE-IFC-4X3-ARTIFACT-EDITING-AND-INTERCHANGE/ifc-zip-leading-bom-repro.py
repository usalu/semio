import io, json, struct, zipfile, zlib
from pathlib import Path
root = Path(__file__).resolve().parent
raw = b"model.ifc"
source = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/📚️examples/🎬️demo/🏗️.ifc").read_bytes()
def extra(name):
    body = struct.pack("<BI", 1, zlib.crc32(raw)) + name.encode("utf8")
    return struct.pack("<HH", 0x7075, len(body)) + body
local_extra, central_extra = extra("\ufeffmodel.ifc"), extra("model.ifc")
crc, size = zlib.crc32(source), len(source)
local = struct.pack("<IHHHHHIIIHH", 0x04034b50, 20, 0, 0, 0, 0, crc, size, size, len(raw), len(local_extra)) + raw + local_extra
central = struct.pack("<IHHHHHHIIIHHHHHII", 0x02014b50, 20, 20, 0, 0, 0, 0, crc, size, size, len(raw), len(central_extra), 0, 0, 0, 0, 0) + raw + central_extra
end = struct.pack("<IHHHHIIH", 0x06054b50, 0, 0, 1, 1, len(central), len(local) + size, 0)
archive = local + source + central + end
assert local_extra[9:].decode("utf8") == "\ufeffmodel.ifc"
assert central_extra[9:].decode("utf8") == "model.ifc"
with zipfile.ZipFile(io.BytesIO(archive)) as z:
    info = z.infolist()[0]
    assert info.filename == "model.ifc" and z.read(info) == source
out = root / "🗑️generated/ifc-zip-leading-bom"
out.mkdir(parents=True, exist_ok=True)
(out / "conflict.ifczip").write_bytes(archive)
print(json.dumps({"local":local_extra[9:].decode("utf8"),"central":central_extra[9:].decode("utf8"),"pythonCentral":info.filename,"payloadBytes":len(source)}))
