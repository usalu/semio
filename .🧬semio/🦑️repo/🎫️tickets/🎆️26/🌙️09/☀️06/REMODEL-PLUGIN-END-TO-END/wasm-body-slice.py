"""🔬 Wrap an exact Wasm function body for isolated disassembly; never execute the slice."""

import argparse
from pathlib import Path

def leb(value):
    result = bytearray()
    while value >= 128:
        result.append((value & 127) | 128)
        value >>= 7
    result.append(value)
    return bytes(result)

def section(kind, body):
    return bytes([kind]) + leb(len(body)) + body

p = argparse.ArgumentParser()
p.add_argument('core', type=Path)
p.add_argument('output', type=Path)
p.add_argument('start', type=int)
p.add_argument('extent', type=int)
a = p.parse_args()
with a.core.open('rb') as source:
    source.seek(a.start)
    body = source.read(a.extent)
if len(body) != a.extent:
    raise ValueError('core body is truncated')
types = b'\x01\x60\x00\x00'
functions = b'\x01\x00'
code = b'\x01' + leb(len(body)) + body
a.output.parent.mkdir(parents=True, exist_ok=True)
a.output.write_bytes(b'\x00asm\x01\x00\x00\x00' + section(1, types) + section(3, functions) + section(10, code))
