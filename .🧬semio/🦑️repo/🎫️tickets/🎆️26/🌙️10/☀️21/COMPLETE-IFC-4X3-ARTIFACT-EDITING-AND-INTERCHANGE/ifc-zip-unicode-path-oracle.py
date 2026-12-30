import hashlib
import io
import json
import os
from pathlib import Path
import struct
import zipfile
import zlib

root = Path(__file__).resolve().parent
fixture = json.loads((root / "ifc-zip-unicode-path.cases.json").read_text(encoding="utf-8"))
source = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/📚️examples/🎬️demo/🏗️.ifc").read_bytes()
out = Path(os.environ.get("IFC_CAPTURE_DIR", str(root / "🗑️generated/ifc-zip-unicode-path")))
out.mkdir(parents=True, exist_ok=True)

def extra(spec, raw):
    if spec is None:
        return b""
    crc = zlib.crc32(raw)
    if spec["crc"] == "stale":
        crc ^= 1
    body = struct.pack("<BI", spec["version"], crc) + spec["name"].encode("utf-8")
    return struct.pack("<HH", 0x7075, len(body)) + body

results = []
for case in fixture["cases"]:
    raw = bytes.fromhex(case["rawHex"])
    local_extra = extra(case.get("local"), raw)
    central_extra = extra(case.get("central"), raw)
    flags = 0x800 if case["utf8"] else 0
    crc, size = zlib.crc32(source), len(source)
    local = struct.pack("<IHHHHHIIIHH", 0x04034b50, 20, flags, 0, 0, 0, crc, size, size, len(raw), len(local_extra)) + raw + local_extra
    central = struct.pack("<IHHHHHHIIIHHHHHII", 0x02014b50, 20, 20, flags, 0, 0, 0, crc, size, size, len(raw), len(central_extra), 0, 0, 0, 0, 0) + raw + central_extra
    end = struct.pack("<IHHHHIIH", 0x06054b50, 0, 0, 1, 1, len(central), len(local) + size, 0)
    archive_bytes = local + source + central + end
    archive = out / (case["id"] + ".ifczip")
    archive.write_bytes(archive_bytes)
    try:
        with zipfile.ZipFile(io.BytesIO(archive_bytes)) as reader:
            entries = reader.infolist()
            assert len(entries) == 1
            name = entries[0].filename
            assert name == case["pythonName"]
            payload = reader.read(entries[0])
            assert payload == source
            oracle = {"name": name, "payloadSha256": hashlib.sha256(payload).hexdigest()}
    except (UnicodeDecodeError, zipfile.BadZipFile) as failure:
        assert type(failure).__name__ == case.get("pythonError")
        oracle = {"error": type(failure).__name__}
    results.append({"id": case["id"], "archive": archive.name, "archiveSha256": hashlib.sha256(archive_bytes).hexdigest(), "oracle": oracle})
(out / "unicode-path-oracle.json").write_text(json.dumps({"sourceSha256": hashlib.sha256(source).hexdigest(), "cases": results}, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
print("IFC Unicode Path fixtures:", out, "source SHA256:", hashlib.sha256(source).hexdigest())
