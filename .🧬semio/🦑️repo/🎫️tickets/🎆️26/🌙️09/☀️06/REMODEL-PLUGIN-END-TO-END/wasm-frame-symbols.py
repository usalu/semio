"""🔎 Resolve WebAssembly function indices without loading the complete core into memory."""

import argparse
import json
from os import SEEK_END


def uint(stream):
    value = 0
    for shift in range(0, 35, 7):
        raw = stream.read(1)
        if not raw:
            raise ValueError("truncated WASM integer")
        byte = raw[0]
        if shift == 28 and byte >= 16:
            break
        value |= (byte & 127) << shift
        if byte < 128:
            return value
    raise ValueError("invalid WASM unsigned 32-bit integer")


def name(stream, end):
    length = uint(stream)
    if stream.tell() + length > end:
        raise ValueError("WASM name exceeds section")
    return stream.read(length).decode("utf-8")


def symbols(stream):
    end = stream.seek(0, SEEK_END)
    stream.seek(0)
    if stream.read(8) != b"\x00asm\x01\x00\x00\x00":
        raise ValueError("expected a version-one core WASM module")
    rows = {}
    exports = {}
    while stream.tell() < end:
        kind = stream.read(1)[0]
        length = uint(stream)
        section_end = stream.tell() + length
        if section_end > end:
            raise ValueError("WASM section exceeds module")
        if kind == 7:
            count = uint(stream)
            for _ in range(count):
                exported = name(stream, section_end)
                descriptor = stream.read(1)
                index = uint(stream)
                if descriptor == b"\x00":
                    exports.setdefault(index, []).append(exported)
            if stream.tell() != section_end:
                raise ValueError("WASM exports did not fill section")
        if kind == 0 and name(stream, section_end) == "name":
            while stream.tell() < section_end:
                subkind = stream.read(1)[0]
                sublength = uint(stream)
                sub_end = stream.tell() + sublength
                if sub_end > section_end:
                    raise ValueError("WASM name subsection exceeds section")
                if subkind == 1:
                    count = uint(stream)
                    for _ in range(count):
                        index = uint(stream)
                        symbol = name(stream, sub_end)
                        if index in rows:
                            raise ValueError(f"duplicate WASM function index {index}")
                        rows[index] = symbol
                    if stream.tell() != sub_end:
                        raise ValueError("WASM function names did not fill subsection")
                stream.seek(sub_end)
        stream.seek(section_end)
    return rows, exports


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("module", type=argparse.FileType("rb"))
    parser.add_argument("--index", type=int, action="append", default=[])
    parser.add_argument("--contains", action="append", default=[])
    args = parser.parse_args()
    with args.module:
        rows, exports = symbols(args.module)
    indexes = set(args.index)
    indexes.update(i for i, symbol in rows.items() if any(text in symbol for text in args.contains))
    indexes.update(i for i, names in exports.items() if any(text in exported for exported in names for text in args.contains))
    selected = {i: {"symbol": rows.get(i), "exports": exports.get(i, [])} for i in sorted(indexes)}
    print(json.dumps({"symbolCount": len(rows), "exportedFunctionCount": len(exports), "functions": selected}, indent=2))


if __name__ == "__main__":
    main()
