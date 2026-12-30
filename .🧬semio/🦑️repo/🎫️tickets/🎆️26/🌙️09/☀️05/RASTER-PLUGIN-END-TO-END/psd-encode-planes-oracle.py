"""🧪 Verify fixture plane boundaries and independent zlib stream equivalence."""
from pathlib import Path
import zlib

fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/composite-encode-planes.txt")
for line in fixture.read_text().splitlines():
    sample, row, encoded = line.split("|")
    sample, row = int(sample), int(row)
    planes = [bytes.fromhex(value) for value in encoded.split(",")]
    assert sample in (1, 2) and row % sample == 0 and all(len(plane) % row == 0 for plane in planes)
    for prediction in (False, True):
        chunks = []
        for plane in planes:
            for offset in range(0, len(plane), row):
                values = [int.from_bytes(plane[i:i + sample], "big") for i in range(offset, offset + row, sample)]
                if prediction:
                    values = [values[0]] + [(value - previous) % (1 << (sample * 8)) for previous, value in zip(values, values[1:])]
                chunks.append(b"".join(value.to_bytes(sample, "big") for value in values))
        full = b"".join(chunks)
        encoder = zlib.compressobj()
        split = b"".join(encoder.compress(chunk) for chunk in chunks) + encoder.flush()
        assert split == zlib.compress(full)
        assert zlib.decompress(split) == full
print("independent zlib fixture vectors passed")
