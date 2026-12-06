"""🧪 Compare Go verify's neutral capture vectors with Python's incremental UTF-8 codec."""
import codecs
import json
from pathlib import Path

root = next(parent for parent in Path(__file__).resolve().parents if (parent/"Cargo.toml").is_file())
fixture = root / "🧰️framework/🔨️modules/🏃️process/🪓️termination/🧪️tests/capture-text.json"
cases = json.loads(fixture.read_text())
for case in cases:
    byte_limit, line_limit = case["limit"]
    decoder = [codecs.getincrementaldecoder("utf-8")(errors="replace") for _ in range(2)]
    lines = [bytearray(), bytearray()]
    raw_bytes = 0
    pieces = []
    overflow = False
    for source, values in case["chunks"]:
        chunk = bytes(values)
        lines[source].extend(chunk)
        raw_bytes += len(chunk)
        line_count = sum(stream.count(10) + bool(stream and stream[-1] != 10) for stream in lines)
        overflow = raw_bytes > byte_limit or line_count > line_limit
        if overflow:
            break
        pieces.append(decoder[source].decode(chunk))
    if not overflow:
        pieces.extend(port.decode(b"", final=True) for port in decoder)
    assert "".join(pieces) == case["output"], case
    assert [raw_bytes, line_count] == case["counts"], case
    assert overflow == case.get("overflow", False), case
print(f"{len(cases)} independent UTF-8 and bounds vectors passed")
