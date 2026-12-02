import argparse
import mmap
import re
from pathlib import Path


def leb(data, position, signed=False):
    value = 0
    for shift in range(0, 35, 7):
        byte = data[position]
        position += 1
        value |= (byte & 127) << shift
        if byte < 128:
            if signed and byte & 64:
                value -= 1 << (shift + 7)
            return value, position
    raise ValueError("invalid i32 LEB")


def section(data, kind):
    position = 8
    while position < len(data):
        size, start = leb(data, position + 1)
        if data[position] == kind:
            return start, start + size
        position = start + size
    raise ValueError(f"missing section {kind}")


def code_frames(data, addresses):
    position, _ = section(data, 10)
    count, position = leb(data, position)
    remaining = sorted(addresses)
    for _ in range(count):
        size, start = leb(data, position)
        position = start + size
        while remaining and remaining[0] < position:
            address = remaining.pop(0)
            if address >= start:
                yield address, start, position
        if not remaining:
            return


def data_ranges(data):
    position, _ = section(data, 11)
    count, position = leb(data, position)
    for _ in range(count):
        flags, position = leb(data, position)
        if flags == 2:
            _, position = leb(data, position)
        offset = None
        if flags != 1:
            if data[position] != 0x41:
                raise ValueError("unsupported data offset")
            offset, position = leb(data, position + 1, signed=True)
            if data[position] != 0x0B:
                raise ValueError("unsupported data offset expression")
            position += 1
        size, position = leb(data, position)
        if offset is not None:
            yield offset, offset + size, position
        position += size


def literals(data, start, stop, ranges):
    found = set()
    position = start
    while (position := data.find(b"A", position, stop)) != -1:
        position += 1
        try:
            value, _ = leb(data, position, signed=True)
        except ValueError:
            continue
        for lower, upper, source in ranges:
            if not lower <= value < upper:
                continue
            begin = source + value - lower
            text = bytes(data[begin:begin + 96]).split(b"\0", 1)[0].decode("utf-8", "ignore")
            candidate = re.match(r"[\w/ .:_()'\u0080-\U0010ffff-]{12,}", text)
            if candidate and candidate[0] not in found:
                found.add(candidate[0])
                yield candidate[0]


parser = argparse.ArgumentParser()
parser.add_argument("core", type=Path)
parser.add_argument("log", type=Path)
parser.add_argument("frames", nargs="+", type=int)
args = parser.parse_args()
lines = args.log.read_text().splitlines()
addresses = {}
for line in lines:
    if "component.core.wasm" not in line:
        continue
    match = re.search(r"wasm-function\[(\d+)\]:(0x[\da-f]+)", line)
    if match and int(match[1]) in args.frames:
        addresses[int(match[2], 16)] = int(match[1])

with args.core.open("rb") as file, mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ) as data:
    ranges = list(data_ranges(data))
    for address, start, stop in code_frames(data, addresses):
        print(f"Frame {addresses[address]} body {stop - start} bytes, PC +{address - start}")
        for text in list(literals(data, start, stop, ranges))[:24]:
            print(f"  {text}")
