import argparse, hashlib
import io, json, struct, zipfile, zlib
from pathlib import Path

cases = json.loads(Path("🧰️framework/🔨️modules/🗜️deflate/🧪️tests/🧫️fixtures/🎒️zip-archive-cases/🔣️.json").read_text())
parser = argparse.ArgumentParser()
parser.add_argument("--wire-output", type=Path)
wire_output = parser.parse_args().wire_output
if wire_output is not None:
    for case, spec in enumerate(cases["archives"]):
        path = wire_output / f"{case}.zip"
        with zipfile.ZipFile(path) as archive:
            assert archive.namelist() == [entry["name"] for entry in spec["entries"]]
            for entry, info in zip(spec["entries"], archive.infolist()):
                raw = entry["text"].encode("utf-8")
                assert info.compress_type == zipfile.ZIP_DEFLATED
                assert info.CRC == zlib.crc32(raw)
                assert archive.read(info) == raw
                assert info.date_time == (1980, 1, 1, 0, 0, 0)
        print(case, len(spec["entries"]), hashlib.sha256(path.read_bytes()).hexdigest())

count = 0
for case in cases["archives"]:
    body, central = bytearray(), bytearray()
    for entry in case["entries"]:
        name, raw = entry["name"].encode(), entry["text"].encode()
        encoder = zlib.compressobj(wbits=-15)
        compressed = encoder.compress(raw) + encoder.flush()
        crc, offset = zlib.crc32(raw), len(body)
        body += struct.pack("<IHHHHHIIIHH", 0x04034b50, 20, 0x800, 8, 0, 33, crc, len(compressed), len(raw), len(name), 0) + name + compressed
        central += struct.pack("<IHHHHHHIIIHHHHHII", 0x02014b50, 20, 20, 0x800, 8, 0, 33, crc, len(compressed), len(raw), len(name), 0, 0, 0, 0, 0, offset) + name
        count += 1
    end = struct.pack("<IHHHHIIH", 0x06054b50, 0, 0, len(case["entries"]), len(case["entries"]), len(central), len(body), 0)
    with zipfile.ZipFile(io.BytesIO(body + central + end)) as archive:
        for entry in case["entries"]:
            info = archive.getinfo(entry["name"])
            assert info.compress_type == zipfile.ZIP_DEFLATED
            assert archive.read(info) == entry["text"].encode()
print(f"{count} deflated metadata entries validated by Python zipfile")
