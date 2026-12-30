import json
import re
from pathlib import Path


def field(value):
    count = len(value)
    prefix = bytes([count]) if count < 128 else bytes([128 | (count % 128), count // 128])
    return prefix + value


def descriptor(identity, revision, filename):
    return b"\x01" + field(identity.encode("utf8")) + revision + field(filename.encode("utf8"))


def decode(raw):
    pos = 1

    def text():
        nonlocal pos
        start = pos
        count = raw[pos] & 127
        if raw[pos] & 128:
            pos += 1
            high = raw[pos]
            if high == 0 or high > 32:
                raise ValueError("noncanonical or excessive count")
            count += high * 128
        pos += 1
        if not 1 <= count <= 4096 or pos + count > len(raw):
            raise ValueError(f"field bound at {start}")
        result = raw[pos:pos + count].decode("utf8")
        pos += count
        return result

    if not raw or raw[0] != 1:
        raise ValueError("tag")
    identity = text()
    revision = raw[pos:pos + 32]
    if len(revision) != 32:
        raise ValueError("revision")
    pos += 32
    filename = text()
    if pos != len(raw):
        raise ValueError("trailing bytes")
    return identity, revision, filename


root = Path(__file__).parent
fixture = json.loads((root / "selected-media-output-vectors.json").read_text())
revision = bytes(range(32))
trace = []
for case in fixture["valid"]:
    raw = descriptor(case["id"], revision, case["filename"])
    assert decode(raw) == (case["id"], revision, case["filename"])
    assert case["total"] == case["received"]
    if "downloadName" in case:
        assert Path(case["filename"]).name == case["downloadName"]
    trace.append({**case, "revision": list(revision), "hex": raw.hex()})
assert max(len(bytes.fromhex(case["hex"])) for case in trace) == 8229
baseline = descriptor("a", revision, "a.txt")
invalid = {
    "bad-tag": b"\x02" + baseline[1:],
    "truncated": baseline[:-1],
    "wrong-id": descriptor("b", revision, "a.txt"),
    "wrong-revision-tail": descriptor("a", bytes(range(31)) + b"\xff", "a.txt"),
    "empty-filename": descriptor("a", revision, ""),
    "oversize-name": descriptor("a", revision, "x" * 4097),
    "noncanonical-length": b"\x01\x81\x00" + baseline[2:],
    "invalid-utf8": b"\x01\x01\xff" + baseline[3:],
    "trailing-data": baseline + b"\x00",
    "bad-mime": baseline,
    "length-disagreement": baseline,
}
assert list(invalid) == fixture["malformed"]
for name, raw in invalid.items():
    mime = "not a MIME" if name == "bad-mime" else "text/plain"
    received = 9 if name == "length-disagreement" else 3
    try:
        identity, canonical, _ = decode(raw)
        assert not (identity == "a" and canonical == revision and re.fullmatch(r"[a-z]+/[a-z-]+", mime) and received == 3), name
    except (ValueError, IndexError):
        pass
target = root / "🗑️generated/selected-media"
target.mkdir(parents=True, exist_ok=True)
(target / "descriptor.json").write_text(json.dumps(trace))
print(f"{len(trace)} exact descriptors, {len(invalid)} malformed or mismatched completion cases")
