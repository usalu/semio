"""🔣 Independently encode and decode the fixed native specular result record."""

import json
from pathlib import Path
import struct
import sys

ticket = Path(__file__).parent
sample = json.loads((ticket / "specular-record.fixture.json").read_text(encoding="utf-8"))
source = sample["sourceId"].encode("utf-8")
listener = sample["receiverId"].encode("utf-8")
header = struct.Struct("<8sIIHH")
metric_row = struct.Struct("<B5d")
record = header.pack(b"ACSPEC01", sample["maxOrder"], sample["pathCount"], len(source), len(listener))
record += source.ljust(512, b"\0")
record += listener.ljust(512, b"\0")
for values in sample["rows"]:
    mask = sum(1 << index for index, value in enumerate(values) if value is not None)
    record += metric_row.pack(mask, *(0 if value is None else value for value in values))

actual = Path(sys.argv[1]).read_bytes()
assert len(actual) == 1331
assert record == actual
identity, order, count, source_bytes, listener_bytes = header.unpack_from(actual)
assert identity == b"ACSPEC01"
assert [order, count] == [sample["maxOrder"], sample["pathCount"]]
assert actual[20:20 + source_bytes].decode("utf-8") == sample["sourceId"]
assert actual[532:532 + listener_bytes].decode("utf-8") == sample["receiverId"]
assert actual[20 + source_bytes:532] == bytes(512 - source_bytes)
assert actual[532 + listener_bytes:1044] == bytes(512 - listener_bytes)
for values, (mask, *numbers) in zip(sample["rows"], metric_row.iter_unpack(actual[1044:])):
    assert [value if mask & (1 << index) else None for index, value in enumerate(numbers)] == values
print(f"Verified {len(actual)} bytes and {len(sample['rows'])} rows against Python struct.")
