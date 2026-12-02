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


def encode(value, signed=False):
    result = bytearray()
    while True:
        byte = value & 127
        value >>= 7
        done = value == 0 and (not signed or not byte & 64) or signed and value == -1 and byte & 64
        result.append(byte if done else byte | 128)
        if done:
            return result


def hook(marker, local):
    return bytes([0x41]) + encode(marker, True) + bytes([0x20]) + encode(local) + bytes([0x10]) + encode(32)


parser = argparse.ArgumentParser()
parser.add_argument("source", type=Path)
parser.add_argument("output", type=Path)
args = parser.parse_args()
probes = {
    224754: [(1, -1001)],
    224545: [(index, -1100 - index) for index in range(9)],
    224544: [(index, -1200 - index) for index in range(6)],
}
with args.source.open("rb") as source, mmap.mmap(source.fileno(), 0, access=mmap.ACCESS_READ) as data, args.output.open("wb") as target:
    if hashlib.sha256(data).hexdigest() not in {
        "ec2353293fef91b9cd19ce4935b44d2c04353ce2f30bf65eab0cc2bef23be33e",
        "96aebe392af2cee785486c4d535151c068c55bc4cbe78c82939f3ab0b3205d15",
    }:
        raise ValueError("Geometry probe requires the exact profiled core digest")
    target.write(data[:8])
    position = 8
    function_base = 0
    while position < len(data):
        kind = data[position]
        size, start = decode(data, position + 1)
        end = start + size
        if kind == 2:
            function_base, _ = decode(data, start)
        if kind != 10:
            target.write(data[position:end])
            position = end
            continue
        count, body = decode(data, start)
        patches = []
        for index in range(function_base, function_base + count):
            body_size, payload = decode(data, body)
            if index in probes:
                loc_count, insertion = decode(data, payload)
                for _ in range(loc_count):
                    _, insertion = decode(data, insertion)
                    insertion += 1
                instructions = b"".join(hook(marker, local) for local, marker in probes[index])
                length = encode(body_size + len(instructions))
                patches.append((body, payload, insertion, length, instructions))
            body = payload + body_size
        if len(patches) != len(probes) or body != end:
            raise ValueError("Could not locate all probe functions")
        delta = sum(len(length) + len(instructions) - (payload - offset) for offset, payload, _, length, instructions in patches)
        target.write(bytes([10]) + encode(size + delta))
        copied = start
        for offset, payload, insertion, length, instructions in patches:
            target.write(data[copied:offset])
            target.write(length)
            target.write(data[payload:insertion])
            target.write(instructions)
            copied = insertion
        target.write(data[copied:end])
        position = end
