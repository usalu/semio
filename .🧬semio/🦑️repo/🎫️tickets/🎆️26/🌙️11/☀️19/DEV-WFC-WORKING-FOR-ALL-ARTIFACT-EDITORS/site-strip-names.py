"""✂️ Removes the `name` custom sections of the core modules embedded in a wasm component and keeps every other section byte for byte.

Usage: site-strip-names.py <component.wasm> <output.wasm> <folder for the stripped core modules>
https://github.com/WebAssembly/component-model/blob/main/design/mvp/Binary.md"""
import hashlib
import mmap
import os
import sys


def leb(data, at):
    value = shift = 0
    while True:
        byte = data[at]
        at += 1
        value |= (byte & 0x7F) << shift
        shift += 7
        if not byte & 0x80:
            return value, at


def encoded(value):
    out = bytearray()
    while True:
        byte, value = value & 0x7F, value >> 7
        out.append(byte | (0x80 if value else 0))
        if not value:
            return bytes(out)


def rebuilt(data, removed, modules):
    """A module or component as a list of pieces, without the `name` custom sections of any module inside."""
    preamble = bytes(data[:8])
    assert preamble[:4] == b"\0asm"
    component = preamble[6:8] == b"\x01\x00"
    pieces, at = [data[:8]], 8
    while at < len(data):
        start, kind = at, data[at]
        size, body = leb(data, at + 1)
        at = body + size
        assert at <= len(data)
        payload = data[body:at]
        if kind == 0 and not component:
            length, name = leb(payload, 0)
            if bytes(payload[name : name + length]) == b"name":
                removed.append(at - start)
                continue
        if component and kind in (1, 4):
            inner = rebuilt(payload, removed, modules)
            total = sum(map(len, inner))
            if total != size:
                pieces += [bytes([kind]), encoded(total), *inner]
            else:
                pieces.append(data[start:at])
            if kind == 1:
                modules.append(inner)
            continue
        pieces.append(data[start:at])
    return pieces


source, output, folder = sys.argv[1:]
with open(source, "rb") as handle:
    view = memoryview(mmap.mmap(handle.fileno(), 0, access=mmap.ACCESS_READ))
removed, modules = [], []
pieces = rebuilt(view, removed, modules)
os.makedirs(folder, exist_ok=True)
for index, module in enumerate(modules):
    with open(os.path.join(folder, f"module{index}.wasm"), "wb") as handle:
        for piece in module:
            handle.write(piece)
digest = hashlib.sha256()
with open(output, "wb") as handle:
    for piece in pieces:
        handle.write(piece)
        digest.update(piece)
print(f"{len(modules)} core modules, {len(removed)} name sections removed ({sum(removed)} bytes), {os.path.getsize(source)} -> {os.path.getsize(output)} bytes, sha256 {digest.hexdigest()}")
