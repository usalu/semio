import argparse
import hashlib
import mmap
from pathlib import Path


def decode(data, position):
    value = 0
    for shift in range(0, 70, 7):
        byte = data[position]
        position += 1
        value |= (byte & 127) << shift
        if byte < 128:
            return value, position
    raise ValueError("Invalid LEB")


def encode(value):
    result = bytearray()
    while value >= 128:
        result.append((value & 127) | 128)
        value >>= 7
    result.append(value)
    return result


parser = argparse.ArgumentParser()
parser.add_argument("source", type=Path)
parser.add_argument("output", type=Path)
args = parser.parse_args()
with args.source.open("rb") as source, mmap.mmap(source.fileno(), 0, access=mmap.ACCESS_READ) as data, args.output.open("wb") as target:
    if hashlib.sha256(data).hexdigest() not in {
        "ec2353293fef91b9cd19ce4935b44d2c04353ce2f30bf65eab0cc2bef23be33e",
        "96aebe392af2cee785486c4d535151c068c55bc4cbe78c82939f3ab0b3205d15",
    }:
        raise ValueError("Unexpected core digest")
    target.write(data[:8])
    position = 8
    while position < len(data):
        kind = data[position]
        size, start = decode(data, position + 1)
        end = start + size
        if kind == 7:
            count, begin = decode(data, start)
            functions = [(b"bim_mesh_probe", 514176), (b"bim_region_run", 224544)]
            row = b"".join(encode(len(name)) + name + bytes((0,)) + encode(index) for name, index in functions)
            entries = encode(count + len(functions))
            target.write(bytes((7,)) + encode(len(entries) + end - begin + len(row)) + entries)
            target.write(data[begin:end])
            target.write(row)
        else:
            target.write(data[position:end])
        position = end
