import hashlib, json
from pathlib import Path

cases = json.loads(Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🧪️tests/🧫️fixtures/head-gather.json").read_text())
for row in cases:
    source = bytes(i % 251 for i in range(row["length"]))
    missing = row["missing"]
    reference = None if missing is not None else source
    chunks = []
    for start in range(0, len(source), 4096):
        end = min(start + 4096, len(source))
        if missing is not None and start <= missing < end:
            chunks = None
            break
        chunks.append(source[start:end])
    result = None if chunks is None else b"".join(chunks)
    assert result == reference
    if result is not None:
        assert hashlib.sha256(result).digest() == hashlib.sha256(source).digest()
print(f"{len(cases)} neutral chunk/fault cases agree with hashlib and byte oracle")

root = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/release-1226/verified-folder-frontier-capture")
archive = (root / "current-photos.semio-archive").read_bytes()
assert hashlib.sha256(archive).hexdigest() == "1636d2d50eb4e2a444312e7400d9ffe6c7c860c2313330122c316c41f5c06e75"
def unsigned(offset):
    value = shift = 0
    while True:
        octet = archive[offset]; offset += 1
        value |= (octet & 127) << shift
        if octet < 128:
            return value, offset
        shift += 7
pack, offset = unsigned(1)
offset += pack
extent, offset = unsigned(offset)
assert (pack, extent, offset, len(archive)) == (667, 5127654, 674, 5128329)
assert offset % 4096 == 674
spr = memoryview(archive)[offset:offset + extent]
pages = [spr[i:i + 4096] for i in range(0, extent, 4096)]
assert len(pages) == 1252 and pages[-1].nbytes == 3558
assert hashlib.sha256(b"".join(pages)).digest() == hashlib.sha256(spr).digest()
print("historical photo: outer SPR offset 674; fresh-field page model 1252 slices, byte-identical")
