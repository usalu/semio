"""Resolve the hottest browser clock call stacks using core Wasm name sections."""

import argparse
from bisect import bisect_right
from collections import Counter
import hashlib
import io
import json
from pathlib import Path
import re
import struct


def uleb(stream):
    value = 0
    for shift in range(0, 35, 7):
        byte = stream.read(1)[0]
        value |= (byte & 127) << shift
        if byte < 128:
            return value
    raise ValueError("invalid u32 LEB128")


def string(stream):
    return stream.read(uleb(stream)).decode("utf-8")


def signed_leb(stream):
    value = 0
    for shift in range(0, 35, 7):
        byte = stream.read(1)[0]
        value |= (byte & 127) << shift
        if byte < 128:
            return value - (1 << (shift + 7)) if byte & 64 else value
    raise ValueError("invalid i32 LEB128")


def sections(stream, end):
    while stream.tell() < end:
        tag = stream.read(1)[0]
        size = uleb(stream)
        start = stream.tell()
        yield tag, start, size
        stream.seek(start + size)


def cores(path):
    with path.open("rb") as stream:
        header = stream.read(8)
        length = path.stat().st_size
        if header == b"\0asm\1\0\0\0":
            yield 8, length - 8
        elif header == b"\0asm\x0d\0\x01\0":
            for tag, start, size in sections(stream, length):
                if tag == 1 and stream.read(8) == b"\0asm\1\0\0\0":
                    yield start + 8, size - 8
        else:
            raise ValueError(f"{path} is not a Wasm binary")


def core_fingerprint(path, start, size):
    fingerprint = {}
    with path.open("rb") as stream:
        stream.seek(start)
        segments = {tag: (offset, length) for tag, offset, length in sections(stream, start + size) if tag in (2, 3, 10)}
        for tag, (offset, length) in segments.items():
            stream.seek(offset)
            digest = hashlib.sha256()
            remaining = length
            while remaining:
                chunk = stream.read(min(remaining, 1024 * 1024))
                if not chunk:
                    raise ValueError(f"{path} ended inside a Wasm section")
                digest.update(chunk)
                remaining -= len(chunk)
            fingerprint[tag] = digest.hexdigest()
    return fingerprint


def function_names(path, wanted, start, size):
    with path.open("rb") as stream:
        stream.seek(start)
        for section, offset, size in sections(stream, start + size):
            end = offset + size
            if section == 0 and string(stream) == "name":
                while stream.tell() < end:
                    ident = stream.read(1)[0]
                    size = uleb(stream)
                    subsection_end = stream.tell() + size
                    if ident == 1:
                        names = {}
                        count = uleb(stream)
                        for _ in range(count):
                            index = uleb(stream)
                            if index in wanted:
                                names[index] = string(stream)
                            else:
                                length = uleb(stream)
                                stream.seek(length, 1)
                        return count, names
                    stream.seek(subsection_end)
    return 0, {}


def clock_stacks(profile):
    nodes = {node["id"]: node for node in profile["nodes"]}
    parents = {child: node["id"] for node in nodes.values() for child in node.get("children", [])}
    stacks = Counter()
    for ident, count in Counter(profile.get("samples", [])).items():
        stack = []
        while ident is not None:
            frame = nodes[ident]["callFrame"]
            stack.append((frame["functionName"], frame["url"], frame["columnNumber"]))
            ident = parents.get(ident)
        for offset, (name, _, _) in enumerate(stack):
            if name in {"_trampoline23", "_trampoline28"}:
                callers = tuple(frame for frame in stack[offset + 1:] if frame[0].startswith("wasm-function["))
                stacks[name, callers[:16]] += count
                break
    return stacks


def source_hints(path, offsets):
    """Find Rust panic-location strings referenced by function bodies at the requested offsets."""
    data = {}
    bodies = {}
    with path.open("rb") as stream:
        start, size = next(cores(path))
        stream.seek(start)
        for tag, _, _ in sections(stream, start + size):
            if tag == 10:
                body_count = uleb(stream)
                pending = iter(sorted(offsets))
                offset = next(pending, None)
                for _ in range(body_count):
                    if offset is None:
                        break
                    body_start = stream.tell()
                    body_size = uleb(stream)
                    end = stream.tell() + body_size
                    while offset is not None and body_start <= offset < end:
                        bodies[offset] = stream.read(body_size)
                        stream.seek(end - body_size)
                        offset = next(pending, None)
                    stream.seek(end)
            if tag == 11:
                segments = uleb(stream)
                total = 0
                for _ in range(segments):
                    kind = uleb(stream)
                    if kind == 2:
                        uleb(stream)
                    if kind in (0, 2):
                        if stream.read(1) != b"\x41":
                            raise ValueError("expected an i32 data address")
                        address = signed_leb(stream)
                        if stream.read(1) != b"\x0b":
                            raise ValueError("expected end of data address")
                    length = uleb(stream)
                    if kind == 1:
                        stream.seek(length, 1)
                        continue
                    total += length
                    if total > 32 * 1024 * 1024:
                        raise ValueError("source-hint data exceeds 32 MiB")
                    data[address] = stream.read(length)
    starts = sorted(data)

    def at(address, length):
        if not starts or address < starts[0]:
            return b""
        start = starts[bisect_right(starts, address) - 1]
        return data[start][address - start:address - start + length]

    result = {}
    for offset, body in bodies.items():
        hints = set()
        for opcode, _ in enumerate(body):
            if body[opcode] != 0x41:
                continue
            try:
                pointer = signed_leb(io.BytesIO(body[opcode + 1:opcode + 6]))
            except (IndexError, ValueError):
                continue
            location = at(pointer, 16)
            if len(location) != 16:
                continue
            address, length, line, column = struct.unpack("<IIII", location)
            if not (8 <= length <= 320 and 0 < line < 100_000 and 0 < column < 10_000):
                continue
            source = at(address, length)
            if len(source) != length or re.search(rb"[\x00-\x1f]", source) or not source.endswith(b".rs"):
                continue
            hints.add(f"{source.decode('utf-8', 'replace')}:{line}:{column}")
        if hints:
            result[offset] = sorted(hints)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profile", type=Path)
    parser.add_argument("cores", type=Path, nargs="+")
    parser.add_argument("--ancestors", type=Path, nargs="*", default=[])
    parser.add_argument("--source-hints", action="store_true")
    args = parser.parse_args()
    stacks = clock_stacks(json.loads(args.profile.read_text()))
    wanted = {int(re.search(r"\[(\d+)\]", name)[1]) for _, stack in stacks for name, _, _ in stack}
    maps = {}
    for core in args.cores:
        start, size = next(cores(core))
        count, names = function_names(core, wanted, start, size)
        print(f"{core.name}: {count} named functions")
        maps[core.name] = names
    if args.ancestors:
        published = args.cores[0]
        start, published_size = next(cores(published))
        fingerprints = core_fingerprint(published, start, published_size)
        for ancestor in args.ancestors:
            for start, size in cores(ancestor):
                if abs(size - published_size) > published_size // 10:
                    continue
                if core_fingerprint(ancestor, start, size) != fingerprints:
                    continue
                count, names = function_names(ancestor, wanted, start, size)
                print(f"{ancestor}: matching code, {count} named functions")
                maps[str(ancestor)] = names
    hot = stacks.most_common(12)
    hints = source_hints(args.cores[0], {offset for (_, stack), _ in hot for _, url, offset in stack if args.cores[0].name in url}) if args.source_hints else {}
    for (marker, stack), count in hot:
        print(f"{marker}: {count} inclusive samples")
        for name, url, offset in stack:
            index = int(re.search(r"\[(\d+)\]", name)[1])
            print(f"  {name} {url}:{offset}")
            if args.cores[0].name in url:
                for hint in hints.get(offset, []):
                    print(f"    source reference {hint}")
            for core, names in maps.items():
                if index in names:
                    print(f"    {core} {names[index]}")


if __name__ == "__main__":
    main()
