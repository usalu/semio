"""📐 Measure a linked Wasm file or the ordered segments of a packed core."""
import argparse
import gzip
import io
import json
from pathlib import Path


class OrderedFiles(io.RawIOBase):
    """🔗 Read consecutive file segments as one bounded stream."""

    def __init__(self, paths):
        super().__init__()
        self.paths = iter(paths)
        self.current = None

    def readable(self):
        return True

    def readinto(self, buffer):
        while self.current is not None or (path := next(self.paths, None)) is not None:
            if self.current is None:
                self.current = path.open("rb")
            size = self.current.readinto(buffer)
            if size > 0:
                return size
            self.current.close()
            self.current = None
        return 0

    def close(self):
        if self.current is not None:
            self.current.close()
        super().close()


CORE_SECTIONS = dict(enumerate((
    "custom", "type", "import", "function", "table", "memory", "global",
    "export", "start", "element", "code", "data", "data-count", "tag",
)))


def unsigned_size(stream, maximum_width=5):
    """🔢 Read a WebAssembly section's unsigned 32-bit LEB128 length."""
    value = 0
    for shift in range(0, min(5, maximum_width) * 7, 7):
        byte = stream.read(1)
        if not byte:
            raise ValueError("Truncated section length")
        part = byte[0]
        if shift == 28 and part > 15:
            raise ValueError("Section length exceeds unsigned 32-bit range")
        value |= (part & 127) << shift
        if not (part & 128):
            return value, shift // 7 + 1
    raise ValueError("Invalid section length")


def measure(stream, extent=None, depth=0):
    """📏 Count decoded bytes and nested core extents without retaining the module."""
    if depth > 64:
        raise ValueError("WebAssembly component nesting exceeds diagnostic limit")
    if extent is not None and extent < 8:
        raise ValueError("Truncated WebAssembly header")
    prefix = stream.read(8)
    if prefix == bytes.fromhex("0061736d01000000"):
        encoding, names = "core", CORE_SECTIONS
    elif prefix == bytes.fromhex("0061736d0d000100"):
        encoding, names = "component", {}
    else:
        raise ValueError("Unrecognized WebAssembly header")
    sections = []
    cores = []
    functions = 0
    size = len(prefix)
    while extent is None or size < extent:
        section = stream.read(1)
        if not section:
            if extent is not None:
                raise ValueError("Truncated nested WebAssembly body")
            break
        section_id = section[0]
        width = extent - size - 1 if extent is not None else 5
        content, length = unsigned_size(stream, width)
        size += 1 + length + content
        if extent is not None and size > extent:
            raise ValueError(f"Truncated section {section_id}")

        remaining = content
        if encoding == "component" and section_id in (1, 4):
            nested = measure(stream, content, depth + 1)
            expected = "core" if section_id == 1 else "component"
            if nested["encoding"] != expected:
                raise ValueError(f"Invalid WebAssembly component section {section_id}")
            cores.extend(nested["coreExtents"])
            remaining = 0
        elif encoding == "core" and section_id == 3:
            functions, width = unsigned_size(stream, content)
            remaining -= width
        while remaining:
            block = stream.read(min(remaining, 1024 * 1024))
            if not block:
                raise ValueError(f"Truncated section {section_id}")
            remaining -= len(block)
        sections.append({
            "id": section_id,
            "name": names.get(section_id),
            "bytes": content,
        })
    if encoding == "core":
        cores.append({"bytes": size, "functions": functions})
    return {"encoding": encoding, "decodedBytes": size, "sections": sections, "coreExtents": cores}


def main():
    """🧪 Print the decoded section measurements as JSON."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--gzip", action="store_true", help="Decode a single gzip stream spanning the paths")
    parser.add_argument("paths", type=Path, nargs="+")
    args = parser.parse_args()
    encoded_bytes = sum(path.stat().st_size for path in args.paths)
    with io.BufferedReader(OrderedFiles(args.paths)) as joined:
        if args.gzip:
            with gzip.GzipFile(fileobj=joined) as decoded:
                result = measure(decoded)
        else:
            result = measure(joined)
    print(json.dumps({"encodedBytes": encoded_bytes, **result}, indent=2))


if __name__ == "__main__":
    main()
