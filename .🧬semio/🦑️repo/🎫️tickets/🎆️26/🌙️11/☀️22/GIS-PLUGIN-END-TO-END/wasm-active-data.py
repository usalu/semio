from pathlib import Path
import mmap
import sys

def leb(data, index, signed=False):
    value = shift = 0
    while True:
        byte = data[index]
        index += 1
        value |= (byte & 127) << shift
        shift += 7
        if byte < 128:
            return (value - (1 << shift) if signed and byte & 64 else value), index

def locate(data):
    index = 8
    while index < len(data):
        section = data[index]
        size, start = leb(data, index + 1)
        if section == 11:
            break
        index = start + size
    else:
        raise ValueError("the module has no data section")
    length, index = leb(data, start)
    for _ in range(length):
        ident, index = leb(data, index)
        address = None
        if ident != 1:
            if ident == 2:
                _, index = leb(data, index)
            if data[index] != 0x41:
                raise ValueError("active data offset is not i32.const")
            address, index = leb(data, index + 1, True)
            if data[index] != 0x0B:
                raise ValueError("active data offset is not closed")
            index += 1
        size, index = leb(data, index)
        if address is not None:
            yield address, address + size, index
        index += size

with Path(sys.argv[1]).open("rb") as module:
    with mmap.mmap(module.fileno(), 0, access=mmap.ACCESS_READ) as data:
        if data[:8] != b"\0asm\1\0\0\0":
            raise ValueError("requires a Core Wasm module")
        segments = list(locate(data))
        for value in map(int, sys.argv[2:]):
            for first, last, start in segments:
                if first <= value < last:
                    pos = start + value - first
                    text = data[max(start, pos - 20):min(start + last - first, pos + 110)]
                    print(value, repr(text))
                    break
            else:
                print(value, "not in active data")
