#!/usr/bin/env python3
"""🪆️ hollow-core.py hollow <component.wasm> <hollow.wasm> <core.wasm> [code bytes, 200000000]: splits a large wasm component for a 32-bit transpiler.

The hollow component keeps every type, import, export, table, memory, global, element, code and custom section except names and debug data; in its largest core module each data segment is empty. jco follows the calls in the functions to see which exports can wait (measured: with empty bodies `stageColdPairPage` lost its `async`); above the given size of code the largest functions are therefore shortened to exactly their calls. <core.wasm> gets the real core module, byte for byte.
See https://webassembly.github.io/spec/core/binary/modules.html and https://github.com/WebAssembly/component-model/blob/main/design/mvp/Binary.md
"""
import mmap
import sys


def number(data, at):
    result = shift = 0
    while True:
        byte = data[at]
        at += 1
        result |= (byte & 127) << shift
        shift += 7
        if byte < 128:
            return result, at


def encoded(value):
    out = bytearray()
    while True:
        byte = value & 127
        value >>= 7
        if value:
            out.append(byte | 128)
        else:
            out.append(byte)
            return bytes(out)


def sections(data, start, end):
    at = start + 8
    while at < end:
        kind = data[at]
        size, body = number(data, at + 1)
        yield kind, at, body, body + size
        at = body + size
    assert at == end, "sections do not fill the module"


def constant(data, at):
    """🧮️ Skips a constant offset expression and returns the place after its `end`."""
    while True:
        op = data[at]
        at += 1
        if op == 0x0B:
            return at
        if op in (0x41, 0x42, 0x23, 0xD2):
            while data[at] & 128:
                at += 1
            at += 1
        elif op in (0x6A, 0x6B, 0x6C, 0x7C, 0x7D, 0x7E):
            pass
        else:
            raise ValueError(f"unexpected opcode {op:#x} in a data offset")


def calls(data, at, stop):
    """📞 The calls of one function body in order, each once: direct, indirect and references to functions."""
    count, at = number(data, at)
    for _ in range(count):
        _, at = number(data, at)
        at += 1
    found = {}
    while at < stop:
        first = at
        op = data[at]
        at += 1
        immediates = 0
        if op in (0x02, 0x03, 0x04, 0x06):
            immediates = 1
        elif op in (0x0C, 0x0D, 0x07, 0x08, 0x09, 0x18, 0x14, 0x15, 0xD5, 0xD6) or 0x20 <= op <= 0x26 or op in (0x3F, 0x40, 0x41, 0x42, 0xD0):
            immediates = 1
        elif 0x28 <= op <= 0x3E:
            align, at = number(data, at)
            immediates = 2 if align & 64 else 1
        elif op == 0x43:
            at += 4
        elif op == 0x44:
            at += 8
        elif op == 0x0E:
            targets, at = number(data, at)
            immediates = targets + 1
        elif op == 0x1C:
            immediates, at = number(data, at)
        elif op in (0x10, 0x12, 0xD2):
            target, at = number(data, at)
            found[(0xD2 if op == 0xD2 else 0x10, encoded(target))] = None
            continue
        elif op in (0x11, 0x13):
            head = at
            _, at = number(data, at)
            _, at = number(data, at)
            found[(0x11, bytes(data[head:at]))] = None
            continue
        elif op == 0xFC:
            sub, at = number(data, at)
            immediates = 0 if sub < 8 else {8: 2, 9: 1, 10: 2, 11: 1, 12: 2, 13: 1, 14: 2, 15: 1, 16: 1, 17: 1}[sub]
        elif op in (0x00, 0x01, 0x05, 0x0A, 0x0B, 0x0F, 0x1A, 0x1B, 0xD1, 0xD3, 0xD4) or 0x45 <= op <= 0xC4:
            pass
        else:
            raise ValueError(f"unknown opcode {op:#x} at {first}")
        for _ in range(immediates):
            while data[at] & 128:
                at += 1
            at += 1
    assert at == stop, "instructions do not fill the body"
    return found


def shortened(data, at, stop):
    """✂️ A valid body with the same calls: `unreachable` before each call makes every operand available and clears the results."""
    out = bytearray(b"\x00")
    for op, target in calls(data, at, stop):
        out += b"\x00" + bytes([op]) + target + (b"\x1a" if op == 0xD2 else b"")
    return bytes(out + b"\x00\x0b")


def hollow_code(data, body, stop, excess):
    count, at = number(data, body)
    bodies = []
    for _ in range(count):
        size, first = number(data, at)
        bodies.append((at, first, first + size))
        at = first + size
    assert at == stop, "functions do not fill the section"
    replaced = {}
    for index in sorted(range(count), key=lambda i: bodies[i][1] - bodies[i][2]):
        if excess <= 0:
            break
        head, first, last = bodies[index]
        short = shortened(data, first, last)
        replaced[index] = encoded(len(short)) + short
        excess -= last - head - len(replaced[index])
    print(f"functions {count}, shortened to their calls {len(replaced)}")
    out = bytearray(encoded(count))
    kept = bodies[0][0]
    for index in sorted(replaced):
        out += data[kept:bodies[index][0]] + replaced[index]
        kept = bodies[index][2]
    return bytes(out + data[kept:stop])


def hollow_module(data, start, end, limit):
    out = bytearray(data[start:start + 8])
    for kind, head, body, stop in sections(data, start, end):
        if kind == 10:
            content = hollow_code(data, body, stop, stop - body - limit)
        elif kind == 11:
            count, at = number(data, body)
            content = bytearray(encoded(count))
            for _ in range(count):
                first = at
                mode, at = number(data, at)
                if mode == 2:
                    _, at = number(data, at)
                if mode in (0, 2):
                    at = constant(data, at)
                content += data[first:at] + b"\x00"
                size, at = number(data, at)
                at += size
            assert at == stop, "data segments do not fill the section"
        elif kind == 0:
            size, at = number(data, body)
            name = bytes(data[at:at + size])
            if name == b"name" or name.startswith(b".debug"):
                continue
            content = data[body:stop]
        else:
            content = data[body:stop]
        out += bytes([kind]) + encoded(len(content)) + bytes(content)
    return bytes(out)


def main():
    if len(sys.argv) not in (5, 6) or sys.argv[1] != "hollow":
        sys.exit(__doc__)
    with open(sys.argv[2], "rb") as source:
        data = mmap.mmap(source.fileno(), 0, access=mmap.ACCESS_READ)
        assert data[:8] == b"\0asm\x0d\0\1\0", "not a wasm component"
        parts = list(sections(data, 0, len(data)))
        largest = max((part for part in parts if part[0] == 1), key=lambda part: part[3] - part[2])
        with open(sys.argv[3], "wb") as out:
            out.write(data[:8])
            for part in parts:
                kind, head, body, stop = part
                if part is largest:
                    content = hollow_module(data, body, stop, int(sys.argv[5]) if len(sys.argv) == 6 else 200_000_000)
                    out.write(bytes([1]) + encoded(len(content)) + content)
                else:
                    out.write(data[head:stop])
        with open(sys.argv[4], "wb") as out:
            out.write(data[largest[2]:largest[3]])
        print(f"component {len(data)}, core module {largest[3] - largest[2]}, core modules {sum(part[0] == 1 for part in parts)}")


main()
