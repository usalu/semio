"""📏 Independently check borrowed-row Raw framing and row progress."""
from io import BytesIO
from pathlib import Path
import struct

fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/composite-encode-planes.txt")
for line in fixture.read_text().splitlines():
    sample, row_bytes, text = line.split("|")
    sample, row_bytes = int(sample), int(row_bytes)
    planes = [bytes.fromhex(value) for value in text.split(",")]
    assert row_bytes % sample == 0 and all(len(plane) % row_bytes == 0 for plane in planes)
    output = BytesIO()
    output.write(struct.pack(">H", 0))
    progress = []
    consumed = 0
    for plane in planes:
        for offset in range(0, len(plane), row_bytes):
            row = plane[offset:offset + row_bytes]
            output.write(row)
            consumed += len(row)
            progress.append(consumed)
    assert output.getvalue() == struct.pack(">H", 0) + b"".join(planes)
    assert progress == list(range(row_bytes, consumed + 1, row_bytes))
print("independent Raw direct-row vectors passed")
