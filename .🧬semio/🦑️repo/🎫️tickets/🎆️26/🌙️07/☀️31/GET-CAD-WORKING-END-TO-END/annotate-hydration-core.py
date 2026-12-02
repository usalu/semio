"""🔬 Add the live hydration phase to an existing component diagnostic label in a private core copy."""

import argparse
import bisect
import re
import hashlib
import mmap
from pathlib import Path


CORE_DIGEST = "9d2ebf6bdb08b3c10ab71f18f28df5694affff4d0ec452bf104618f381cb82a5"
CODE_START = 1_992_125
CODE_END = 287_883_746
FIRST_DATA = 287_883_763
DATA_BYTES = 11_688_256
DATA_BASE = 8_388_608
IMPORTS = 74
LABEL = b"member-open.history.hydrate"
LEB = b"[\x80-\xff]*[\x00-\x7f]"
MEMBER_CALL = re.compile(b"\x20\x01\x41(" + LEB + b")\x6a\x22.\x20\x02\x20.\x41(" + LEB + b")\x6a\x10(" + LEB + b")", re.S)
STORE_CALL = re.compile(b"\x20.\x20\x01\x20\x02\x20\x03\x10(" + LEB + b")", re.S)
PHASE_FIELD = re.compile(b"\x20\x01\x2d\x00(" + LEB + b")\x0e\x22", re.S)
ACTIVE_FIELD = re.compile(b"\x20.\x41\x08\x6a\x20\x01\x41(" + LEB + b")\x6a\x20\x02\x20.\x41\x0c\x6a\x10", re.S)


def decode_leb(binary, offset):
    value = shift = 0
    while True:
        byte = binary[offset]
        offset += 1
        value |= (byte & 127) << shift
        if byte < 128:
            return value, offset
        shift += 7


def encode_leb(value, signed=False):
    result = bytearray()
    while True:
        byte = value & 127
        value >>= 7
        more = value != 0 or signed and byte & 64
        result.append(byte | (128 if more else 0))
        if not more:
            return result


def op(code, *arguments):
    return bytes([code]) + b"".join(encode_leb(value, signed=code == 0x41) for value in arguments)


def annotation(site, pointer, phase_offset, active_offset, grant_offset):
    start = pointer + len(LABEL) - 7
    ordinal = op(0x20, 1) + op(0x2d, 0, phase_offset)
    active = op(0x20, 1) + op(0x28, 2, active_offset) + op(0x45) + op(0x45)
    copy = op(0x20, 4) + op(0x28, 2, grant_offset + 4)
    width = op(0x41, 32) + copy + op(0x67) + op(0x6b)

    def digit(value, instruction):
        return value + op(0x41, 10) + op(instruction)

    values = (op(0x41, site // 10), op(0x41, site % 10), digit(ordinal, 0x6e), digit(ordinal, 0x70), active, digit(width, 0x6e), digit(width, 0x70))
    return b"".join(op(0x23, 2) + op(0x41, start + index) + op(0x6a) + value + op(0x41, 48) + op(0x6a) + op(0x3a, 0, 0) for index, value in enumerate(values))


def locations(binary, functions):
    starts = [body for _, body, _ in functions]
    cursor = FIRST_DATA
    patches = {}
    while True:
        location = binary.find(LABEL, cursor, FIRST_DATA + DATA_BYTES)
        if location < 0:
            break
        cursor = location + len(LABEL)
        pointer = DATA_BASE + location - FIRST_DATA
        padded = bytes([(pointer >> shift) & 127 | 128 for shift in (0, 7, 14, 21)] + [(pointer >> 28) & 127])
        location = binary.find(bytes([0x41]) + padded, CODE_START, CODE_END)
        section = bisect.bisect_right(starts, location) - 1
        assert section >= 0 and section not in patches
        hydration, grant, store_call = (decode_leb(value, 0)[0] for value in MEMBER_CALL.search(binary[location:location + 128]).groups())
        store_body = starts[store_call - IMPORTS]
        step_call = decode_leb(STORE_CALL.search(binary[store_body:store_body + 150])[1], 0)[0]
        step_body = starts[step_call - IMPORTS]
        code = binary[step_body:step_body + 515]
        phase = decode_leb(PHASE_FIELD.search(code)[1], 0)[0]
        active = decode_leb(ACTIVE_FIELD.search(code)[1], 0)[0]
        site = len(patches)
        print(f"site {site:02} code {location}, hydration {hydration}, phase {phase}, active {active}, grant {grant}")
        patches[section] = (location, annotation(site, pointer, hydration + phase, hydration + active, grant))
    assert len(patches) == 18
    return patches


def write_core(source, output, fund_bind):
    with source.open("rb") as file, mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ) as binary:
        assert hashlib.sha256(binary).hexdigest() == CORE_DIGEST
        position = 8
        while binary[position] != 10:
            size, body = decode_leb(binary, position + 1)
            position = body + size
        section_size, section_body = decode_leb(binary, position + 1)
        count, cursor = decode_leb(binary, section_body)
        functions = []
        for _ in range(count):
            size, body = decode_leb(binary, cursor)
            functions.append((cursor, body, body + size))
            cursor = body + size
        assert section_body == CODE_START and cursor == CODE_END
        patches = locations(binary, functions)
        if fund_bind:
            bind_offset = 105_851_734
            assert binary[bind_offset:bind_offset + 8] == bytes.fromhex("200541a0244f0d01")
            index = bisect.bisect_right([body for _, body, _ in functions], bind_offset) - 1
            assert index not in patches
            copy = op(0x20, 3) + op(0x28, 2, 4)
            quote = op(0x41, 4640)
            fund = copy + quote + op(0x4f) + bytes.fromhex("0440") + quote + op(0x21, 5) + op(0x0b)
            patches[index] = (bind_offset, fund)
        extent = 0
        for index, (location, extra) in patches.items():
            start, body, end = functions[index]
            new_size = encode_leb(end - body + len(extra))
            patches[index] = (location, extra, new_size)
            extent += len(extra) + len(new_size) - (body - start)

        def copy(target, start, end):
            for offset in range(start, end, 4 << 20):
                target.write(binary[offset:min(end, offset + (4 << 20))])

        with output.open("xb") as target:
            copy(target, 0, position + 1)
            target.write(encode_leb(section_size + extent))
            cursor = section_body
            for index, (location, extra, new_size) in sorted(patches.items()):
                start, body, end = functions[index]
                copy(target, cursor, start)
                target.write(new_size)
                copy(target, body, location)
                target.write(extra)
                cursor = location
            copy(target, cursor, len(binary))
    print(output, output.stat().st_size)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--fund-model-bind", action="store_true")
    args = parser.parse_args()
    write_core(args.source, args.output, args.fund_model_bind)
