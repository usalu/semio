"""📐 Verify streamed checkpoint fixture bytes with Python standard libraries."""
from hashlib import sha256
from itertools import cycle, islice
from json import loads
from pathlib import Path
from struct import pack
from sys import argv

fixture = loads(Path(argv[1]).read_text())
numbers = islice(cycle(fixture["values"]), fixture["rows"])
parts = [(b"book.lengths", b"".join(pack("<H", value) for value in numbers)),
         (b"book.pages", bytes([1, 2, 3, 4, 5]))]
directory = b"".join(pack("<24sQ", name, len(data)) for name, data in parts)
payload = directory + b"".join(data for _, data in parts)
head = pack("<8s6IQ", b"SEMIOSNP", 1, 2, 3, 2, 1, len(parts), len(payload)) + sha256(payload).digest()
full = head + sha256(head).digest()[:8] + bytes(16) + payload
torn = bytes(96) + payload[:fixture["cutAfter"]]
for field, data in [("sha256", full), ("cutSha256", torn)]:
    result = sha256(data).hexdigest()
    if fixture[field]:
        assert result == fixture[field], field
    print(field, len(data), result)
