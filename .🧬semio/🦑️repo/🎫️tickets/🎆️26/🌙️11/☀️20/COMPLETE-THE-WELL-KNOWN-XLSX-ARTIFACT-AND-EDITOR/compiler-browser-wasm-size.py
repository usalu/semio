"""📏️ Reports linked browser Wasm code and debug sections without loading the complete files."""

from pathlib import Path
import sys


def uleb(stream):
    """🔢️ Reads one bounded unsigned Wasm section integer."""
    value = 0
    for shift in range(0, 35, 7):
        byte = stream.read(1)[0]
        value |= (byte & 127) << shift
        if byte < 128:
            return value
    raise ValueError("Invalid Wasm section length")


def sections(path):
    """📦️ Counts the bytes of each section in a complete version-1 core module."""
    with path.open("rb") as stream:
        assert stream.read(8) == b"\x00asm\x01\x00\x00\x00"
        while raw := stream.read(1):
            identifier = raw[0]
            size = uleb(stream)
            end = stream.tell() + size
            assert end <= path.stat().st_size
            name = stream.read(uleb(stream)).decode("utf-8") if identifier == 0 else str(identifier)
            yield name, size
            stream.seek(end)


for argument in sys.argv[1:]:
    path = Path(argument)
    print(path.name)
    for name, size in sorted(sections(path), key=lambda row: row[1], reverse=True):
        if size >= 1 << 20 or name == "10":
            print(f"{name:28} {size / (1 << 20):8.2f} MiB")
