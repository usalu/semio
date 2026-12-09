from pathlib import Path
import mmap
import re
import sys

def leb(data, start, end):
    number = 0
    for shift in range(0, 35, 7):
        assert start < end
        byte = data[start]
        start += 1
        number |= (byte & 127) << shift
        if not byte & 128:
            return number, start
    raise ValueError("invalid Wasm u32")

def text(data, start, end):
    size, start = leb(data, start, end)
    assert start + size <= end
    return data[start:start + size].decode(), start + size

def function_names(data):
    assert data[:8] == b"\x00asm\x01\x00\x00\x00"
    cursor = 8
    while cursor < len(data):
        section = data[cursor]
        size, start = leb(data, cursor + 1, len(data))
        cursor = start + size
        assert cursor <= len(data)
        if section != 0:
            continue
        name, start = text(data, start, cursor)
        if name != "name":
            continue
        while start < cursor:
            subtype = data[start]
            size, body = leb(data, start + 1, cursor)
            start = body + size
            assert start <= cursor
            if subtype != 1:
                continue
            count, body = leb(data, body, start)
            for _ in range(count):
                index, body = leb(data, body, start)
                name, body = text(data, body, start)
                yield index, name
            assert body == start

with Path(sys.argv[1]).open("rb") as stream, mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as data:
    names = dict(function_names(data))
    print("Function names:", len(names))
    for value in sys.argv[2:]:
        if value.isdecimal():
            print(value, names.get(int(value), "<not named>"))
        else:
            matches = [(index, name) for index, name in names.items() if re.search(value, name)]
            print(value, len(matches))
            for index, name in matches[:24]:
                print(index, name)
