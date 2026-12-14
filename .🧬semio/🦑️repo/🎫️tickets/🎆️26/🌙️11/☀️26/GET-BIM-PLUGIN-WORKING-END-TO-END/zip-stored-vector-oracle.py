import io, json, zipfile, zlib
from pathlib import Path

cases = json.loads(Path("🧰️framework/🔨️modules/🗜️deflate/🧪️tests/🧫️fixtures/🎒️zip-archive-cases/🔣️.json").read_text())
count = 0
for case in cases["archives"]:
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w", compression=zipfile.ZIP_STORED) as archive:
        for entry in case["entries"]:
            archive.writestr(entry["name"], entry["text"].encode())
    with zipfile.ZipFile(io.BytesIO(buffer.getvalue())) as archive:
        for entry in case["entries"]:
            data = entry["text"].encode()
            info = archive.getinfo(entry["name"])
            assert info.compress_type == zipfile.ZIP_STORED
            assert info.CRC == zlib.crc32(data)
            assert archive.read(info) == data
            count += 1
print(f"{count} stored entries validated by Python zipfile")
