import json
import os
import sys


def varuint32(file):
    value = 0
    for shift in range(0, 35, 7):
        byte = file.read(1)[0]
        value |= (byte & 127) << shift
        if byte < 128:
            if value >= 1 << 32:
                raise ValueError("Section extent exceeds the WebAssembly format")
            return value
    raise ValueError("Unterminated section extent")


def walk(file, end, depth=0):
    if depth > 64:
        raise ValueError("Component nesting exceeds the audit limit")
    header = file.read(8)
    if header not in (b"\x00asm\x01\x00\x00\x00", b"\x00asm\x0d\x00\x01\x00"):
        raise ValueError("Invalid WebAssembly header")
    component = header[4] == 13
    modules = []
    length = 8
    while file.tell() < end:
        start = file.tell()
        section = file.read(1)[0]
        size = varuint32(file)
        section_end = file.tell() + size
        if section_end > end:
            raise ValueError("Section extends past its module")
        if component and section in (1, 4):
            stripped, nested = walk(file, section_end, depth + 1)
            if section == 1:
                modules.append({"rawBytes": size, "strippedBytes": stripped})
            modules.extend(nested)
            length += 1 + max(1, (stripped.bit_length() + 6) // 7) + stripped
        elif not component and section == 0:
            name_length = varuint32(file)
            if file.tell() + name_length > section_end:
                raise ValueError("Custom section name exceeds its section")
            if not file.read(min(name_length, 6)).startswith(b".debug"):
                length += section_end - start
        else:
            length += section_end - start
        file.seek(section_end)
    if file.tell() != end:
        raise ValueError("Incomplete WebAssembly module")
    return length, modules


with open(sys.argv[1], "rb") as file:
    size = os.fstat(file.fileno()).st_size
    stripped, cores = walk(file, size)
    if os.fstat(file.fileno()).st_size != size:
        raise ValueError("Component changed during inspection")
    print(json.dumps({"rawBytes": size, "strippedBytes": stripped, "cores": cores}))
