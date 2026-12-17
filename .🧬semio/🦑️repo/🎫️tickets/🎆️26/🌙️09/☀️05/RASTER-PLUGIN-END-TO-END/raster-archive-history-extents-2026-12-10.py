"""📐 Verify structural byte extents without decoding or printing the saved raster content."""
from argparse import ArgumentParser
from hashlib import sha256
from pathlib import Path
import json

class Reader:
    def __init__(self, data):
        self.data = memoryview(data)
        self.at = 0

    def bytes(self, length):
        end = self.at + length
        assert 0 <= length and end <= len(self.data)
        value = self.data[self.at:end]
        self.at = end
        return value

    def byte(self):
        return self.bytes(1)[0]

    def uleb(self):
        value = 0
        for shift in range(0, 70, 7):
            byte = self.byte()
            assert shift < 63 or byte <= 1
            value |= (byte & 127) << shift
            if byte < 128:
                assert not shift or byte
                return value
        raise ValueError("Invalid varint")

    def extent(self):
        return self.bytes(self.uleb())

    def identity(self):
        tag = self.byte()
        assert 0 <= tag <= 3
        if tag == 0:
            self.extent()
        else:
            self.uleb()
            if tag == 2:
                self.bytes(16)

    def timestamp(self):
        tag = self.byte()
        if tag == 0:
            self.extent()
        else:
            assert tag in (1, 2)
            self.uleb()

    def mutations(self):
        count = self.uleb()
        assert count <= 16384
        result = []
        for _ in range(count):
            tag = self.byte()
            assert tag in (1, 2, 3)
            text = self.extent() if tag & 1 else b""
            binary = self.extent() if tag & 2 else b""
            result.append({"textBytes": len(text), "binaryBytes": len(binary),
                           "binaryDigest": sha256(binary).hexdigest() if binary else None})
        return result

parser = ArgumentParser()
parser.add_argument("archive", type=Path)
archive = Reader(parser.parse_args().archive.read_bytes())
assert archive.byte() == 1
parent_pack = archive.extent()
parent_spr = archive.extent()
assert archive.uleb() == 0 and archive.at == len(archive.data)
spr = Reader(parent_spr)
assert bytes(spr.bytes(8)) == b"\x89SPR\r\n\x1a\n"
spr.bytes(24)
forwards = []
inverses = []
while spr.at < len(spr.data):
    frame = Reader(spr.extent())
    spr.bytes(8)
    kind, flags = frame.byte(), frame.byte()
    if kind != 4:
        continue
    assert flags == 2 and frame.byte() == 2
    presence = frame.byte()
    assert presence & 12 == 0
    frame.identity()
    frame.timestamp()
    if presence & 1:
        frame.identity()
    if presence & 2:
        frame.timestamp()
    if presence & 64:
        frame.extent()
    if presence & 128:
        frame.extent()
    line = frame.byte()
    assert line in (0, 1)
    if line:
        frame.extent()
    forwards.append(frame.mutations())
    inverses.append(frame.mutations() if presence & 32 else [])
assert forwards and len(forwards) == len(inverses)
print(json.dumps({"packBytes": len(parent_pack), "sprBytes": len(parent_spr),
                  "forward": forwards, "inverse": inverses}))
