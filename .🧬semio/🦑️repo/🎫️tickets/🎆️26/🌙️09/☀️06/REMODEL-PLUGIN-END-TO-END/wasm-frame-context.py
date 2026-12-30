"""🔬 Match exact wasm frame offsets and identify text referenced from their function bodies."""

import argparse
import io
import json
from os import SEEK_END
from pathlib import Path
import re
import runpy
import struct


readers = runpy.run_path(str(Path(__file__).with_name("wasm-frame-symbols.py")))
uint = readers["uint"]
name = readers["name"]


def signed(stream):
    value = 0
    for shift in range(0, 35, 7):
        data = stream.read(1)
        if not data:
            raise ValueError("truncated signed integer")
        byte = data[0]
        value |= (byte & 127) << shift
        if byte < 128:
            return value - (1 << (shift + 7)) if byte & 64 else value
    raise ValueError("invalid signed integer")


def limits(stream):
    flags = uint(stream)
    if flags & ~3:
        raise ValueError("expected 32-bit memory or table limits")
    uint(stream)
    if flags & 1:
        uint(stream)


def value_type(stream):
    encoding = stream.read(1)
    if encoding in (b"\x63", b"\x64"):
        signed(stream)


def imported_functions(stream, end):
    imports = 0
    for _ in range(uint(stream)):
        name(stream, end)
        name(stream, end)
        kind = stream.read(1)
        if kind == b"\x00":
            uint(stream)
            imports += 1
        elif kind == b"\x01":
            value_type(stream)
            limits(stream)
        elif kind == b"\x02":
            limits(stream)
        elif kind == b"\x03":
            value_type(stream)
            stream.read(1)
        elif kind == b"\x04":
            stream.read(1)
            uint(stream)
        else:
            raise ValueError("unknown WASM import descriptor")
    if stream.tell() != end:
        raise ValueError("WASM imports did not fill section")
    return imports


def frames(stream, requested):
    end = stream.seek(0, SEEK_END)
    stream.seek(0)
    if stream.read(8) != b"\x00asm\x01\x00\x00\x00":
        raise ValueError("expected a version-one core WASM module")
    imported, bodies, data = 0, {}, []
    while stream.tell() < end:
        kind = stream.read(1)[0]
        size = uint(stream)
        section_end = stream.tell() + size
        if section_end > end:
            raise ValueError("WASM section exceeds module")
        if kind == 2:
            imported = imported_functions(stream, section_end)
        if kind == 10:
            for index in range(imported, imported + uint(stream)):
                count = uint(stream)
                start = stream.tell()
                if start + count > section_end:
                    raise ValueError("WASM function exceeds code section")
                if index in requested:
                    bodies[index] = (start, stream.read(count))
                else:
                    stream.seek(count, 1)
        if kind == 11:
            for _ in range(uint(stream)):
                flags = uint(stream)
                if flags not in (0, 1, 2):
                    raise ValueError("unsupported WASM data segment")
                memory = uint(stream) if flags == 2 else 0
                address = None
                if flags != 1:
                    if stream.read(1) != b"\x41":
                        raise ValueError("expected static WASM data address")
                    address = signed(stream)
                    if stream.read(1) != b"\x0b":
                        raise ValueError("unexpected WASM data offset expression")
                extent = uint(stream)
                if stream.tell() + extent > section_end:
                    raise ValueError("WASM data segment exceeds section")
                if memory == 0 and address is not None:
                    data.append((address, stream.read(extent)))
                else:
                    stream.seek(extent, 1)
        stream.seek(section_end)
    return bodies, data


def memory(data, address, count):
    for first, payload in reversed(data):
        delta = address - first
        if 0 <= delta < len(payload):
            return payload[delta:delta+count]
    return b""


def references(body, data, terms):
    matches = {}
    for immediate in re.finditer(rb"\x41", body):
        reader = io.BytesIO(body[immediate.end():immediate.end()+5])
        try:
            address = signed(reader)
        except ValueError:
            continue
        payload = memory(data, address, 160)
        candidates = [payload]
        if len(payload) >= 8:
            pointer, extent = struct.unpack_from("<II", payload)
            if 10 <= extent <= 180:
                candidates.append(memory(data, pointer, extent))
        for candidate in candidates:
            for term in terms:
                if term.encode() in candidate:
                    matches.setdefault(term, set()).add(address)
    return {term: sorted(addresses) for term, addresses in sorted(matches.items())}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("module", type=argparse.FileType("rb"))
    p.add_argument("stack", type=Path)
    p.add_argument("source", nargs="+", type=Path)
    args = p.parse_args()
    observations = json.loads(args.stack.read_text())["records"]
    frame_set = next(row["stackTrace"]["callFrames"] for row in observations if row["kind"] == "console" and row["text"].startswith("[semio-plugin panic]"))
    requested = {int(row["functionName"][5:]): row["columnNumber"] for row in frame_set if re.fullmatch(r"\$func[0-9]+", row["functionName"])}
    with args.module:
        bodies, data = frames(args.module, requested)
    if len(bodies) != len(requested):
        raise ValueError("a chromium frame index is missing from this core")
    terms = {label for source in args.source for text in source.read_text().splitlines() for label in re.findall(r'"([^"\\]{20,130})"', text) if " " in label and not label[:1].isspace()}
    evidence = []
    for index, offset in requested.items():
        start, body = bodies[index]
        if not start <= offset < start + len(body):
            raise ValueError(f"frame {index} offset does not match the served core: {offset}")
        matched = references(body, data, terms)
        if matched:
            evidence.append({"function": index, "offset": offset, "start": start, "extent": len(body), "text": matched})
    print(json.dumps({"checkedFrames": len(requested), "matches": evidence}, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
