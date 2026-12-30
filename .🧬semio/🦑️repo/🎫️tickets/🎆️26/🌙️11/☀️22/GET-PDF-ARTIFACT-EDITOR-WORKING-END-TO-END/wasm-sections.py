"""📏️ Prints the size of every large section of a wasm module or component, descending into nested modules."""
import json
import mmap
import pathlib
import re
import sys


def leb(data, offset):
    result = shift = 0
    while True:
        byte = data[offset]
        offset += 1
        result |= (byte & 127) << shift
        shift += 7
        if byte < 128:
            return result, offset


def walk(data, offset, end, depth):
    component = data[offset + 4:offset + 8] == b"\x0d\0\x01\0"
    offset += 8
    while offset < end:
        kind = data[offset]
        size, start = leb(data, offset + 1)
        name = ""
        if kind == 0:
            length, text = leb(data, start)
            name = bytes(data[text:text + length]).decode("utf8", "replace")
        nested = component and kind in (1, 4)
        if size > 200000:
            print("  " * depth, "component" if component else "core", kind, name, size)
        if nested:
            walk(data, start, start + size, depth + 1)
        offset = start + size


def main(target):
    paths = [target]
    if target.endswith(".json"):
        text = pathlib.Path(target).read_text() + pathlib.Path(target + ".receipt.json").read_text()
        paths = sorted({p for p in re.findall(r'"(/[^"]*\.wasm)"', text) if "pdf_1_7" in p})
    for path in paths:
        if not pathlib.Path(path).is_file():
            print("missing", path)
            continue
        with open(path, "rb") as handle, mmap.mmap(handle.fileno(), 0, access=mmap.ACCESS_READ) as data:
            print(path, len(data))
            walk(data, 0, len(data), 0)


main(sys.argv[1])
