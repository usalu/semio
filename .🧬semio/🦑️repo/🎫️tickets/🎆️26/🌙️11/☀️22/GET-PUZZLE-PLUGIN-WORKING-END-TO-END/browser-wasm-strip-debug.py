#!/usr/bin/env python3
"""✂️ Copies Wasm sections without decoding the module and discards optional debug metadata."""

import argparse
from pathlib import Path
from shutil import copyfileobj


def read_word(source):
    value = 0
    for shift in range(0, 35, 7):
        byte = source.read(1)
        if not byte:
            raise EOFError("truncated section length")
        value |= (byte[0] & 127) << shift
        if byte[0] < 128:
            return value
    raise ValueError("invalid section length")


class Section:
    def __init__(self, source, remaining):
        self.source = source
        self.remaining = remaining

    def read(self, length):
        data = self.source.read(min(length, self.remaining))
        if self.remaining and not data:
            raise EOFError("truncated section")
        self.remaining -= len(data)
        return data


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("original", type=Path)
parser.add_argument("output", type=Path)
args = parser.parse_args()
with args.original.open("rb") as source, args.output.open("xb") as target:
    header = source.read(8)
    if header != b"\0asm\x01\0\0\0":
        raise ValueError("expected a core WebAssembly module")
    target.write(header)
    saw_binding_metadata = False
    while kind := source.read(1):
        section_start = source.tell() - 1
        length = read_word(source)
        data_start = source.tell()
        name = b""
        if kind == b"\0":
            name_length = read_word(source)
            if source.tell() - data_start + name_length > length:
                raise ValueError("custom section name exceeds the section")
            name = source.read(name_length)
            saw_binding_metadata |= name == b"__wasm_bindgen_unstable"
        if name == b"name" or name.startswith(b".debug_"):
            source.seek(data_start + length)
        else:
            source.seek(section_start)
            copyfileobj(Section(source, data_start + length - section_start), target, 1 << 20)
    if not saw_binding_metadata:
        raise ValueError("module lacks wasm-bindgen metadata")
print(f"Streamed {args.original.stat().st_size} bytes into {args.output.stat().st_size} bytes")
