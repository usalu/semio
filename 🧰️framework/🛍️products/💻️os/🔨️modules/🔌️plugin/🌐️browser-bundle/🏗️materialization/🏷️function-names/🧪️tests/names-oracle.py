"""🔎️ Independent oracle of the function name map: hand-assembles tiny core modules, parses the `name` section's function subsection (the logic of the profiling scratch parser `names2.py`), counts imports, and demangles Rust legacy symbols by regular expressions rather than by the scanner of the TypeScript and Rust implementations.
Usage: names-oracle.py fixtures   -> prints the case list as JSON
       names-oracle.py parse HEX  -> prints one sidecar body as JSON for the given module bytes
"""
import json
import re
import sys


def uleb(value):
    out = bytearray()
    while True:
        byte = value & 127
        value >>= 7
        out.append(byte | (128 if value else 0))
        if not value:
            return bytes(out)


def read_uleb(data, at):
    result, shift = 0, 0
    while True:
        byte = data[at]
        at += 1
        result |= (byte & 127) << shift
        shift += 7
        if not byte & 128:
            return result, at


def text(value):
    raw = value.encode("utf8")
    return uleb(len(raw)) + raw


def section(section_id, body):
    return bytes([section_id]) + uleb(len(body)) + body


def custom(name, body):
    return section(0, text(name) + body)


def subsection(kind, body):
    return bytes([kind]) + uleb(len(body)) + body


def name_map(entries):
    return uleb(len(entries)) + b"".join(uleb(index) + text(name) for index, name in entries)


def module(imports, defined, names=None, producers=False):
    out = b"\0asm\1\0\0\0" + section(1, uleb(1) + b"\x60\x00\x00")
    if imports:
        out += section(2, uleb(len(imports)) + b"".join(imports))
    out += section(3, uleb(defined) + b"\x00" * defined)
    out += section(10, uleb(defined) + (uleb(2) + b"\x00\x0b") * defined)
    if producers:
        out += custom("producers", b"\x00")
    if names is not None:
        out += custom("name", names)
    return out


FUNCTION_IMPORT = lambda mod, name: text(mod) + text(name) + b"\x00\x00"
TABLE_IMPORT = text("env") + text("table") + b"\x01\x70\x01\x01\x04"
MEMORY_IMPORT = text("env") + text("memory") + b"\x02\x00\x01"
GLOBAL_IMPORT = text("env") + text("g") + b"\x03\x7f\x00"

ESCAPES = {"SP": "@", "BP": "*", "RF": "&", "LT": "<", "GT": ">", "LP": "(", "RP": ")", "C": ","}


def demangle(symbol):
    match = re.fullmatch(r"_ZN((?:\d+[^\d].*)?)E", symbol)
    if not match:
        return symbol
    rest, parts = match.group(1), []
    while rest:
        length = re.match(r"\d+", rest)
        if not length:
            return symbol
        size = int(length.group(0))
        parts.append(rest[length.end():length.end() + size])
        rest = rest[length.end() + size:]
    if len(parts) > 1 and re.fullmatch(r"h[0-9a-f]{16}", parts[-1]):
        parts.pop()
    def one(part):
        part = re.sub(r"^_\$", "$", part)
        part = part.replace("..", "::")
        part = re.sub(r"\$u([0-9a-f]+)\$", lambda hit: chr(int(hit.group(1), 16)), part)
        return re.sub(r"\$([A-Z]+)\$", lambda hit: ESCAPES.get(hit.group(1), hit.group(0)), part)
    return "::".join(one(part) for part in parts)


def parse(data):
    assert data[:8] == b"\0asm\1\0\0\0"
    at, imported, defined, names = 8, 0, 0, {}
    while at < len(data):
        section_id = data[at]
        length, start = read_uleb(data, at + 1)
        end = start + length
        body = data[start:end]
        if section_id == 2:
            count, cursor = read_uleb(body, 0)
            for _ in range(count):
                for _ in range(2):
                    size, cursor = read_uleb(body, cursor)
                    cursor += size
                kind = body[cursor]
                cursor += 1
                if kind == 0:
                    imported += 1
                    _, cursor = read_uleb(body, cursor)
                elif kind == 1:
                    flags = body[cursor + 1]
                    cursor += 2
                    _, cursor = read_uleb(body, cursor)
                    if flags & 1:
                        _, cursor = read_uleb(body, cursor)
                elif kind == 2:
                    flags = body[cursor]
                    cursor += 1
                    _, cursor = read_uleb(body, cursor)
                    if flags & 1:
                        _, cursor = read_uleb(body, cursor)
                else:
                    cursor += 2
        elif section_id == 3:
            defined, _ = read_uleb(body, 0)
        elif section_id == 0:
            size, cursor = read_uleb(body, 0)
            if body[cursor:cursor + size] == b"name":
                cursor += size
                while cursor < len(body):
                    kind = body[cursor]
                    sub_length, sub_start = read_uleb(body, cursor + 1)
                    if kind == 1:
                        count, entry = read_uleb(body, sub_start)
                        for _ in range(count):
                            index, entry = read_uleb(body, entry)
                            size, entry = read_uleb(body, entry)
                            names[index] = body[entry:entry + size].decode("utf8")
                            entry += size
                    cursor = sub_start + sub_length
        at = end
    return {"imported": imported, "functions": imported + defined, "names": {str(i): demangle(names[i]) for i in sorted(names)}}


CASES = [
    ("no name section keeps an empty map", module([FUNCTION_IMPORT("env", "f")], 1, None, True)),
    ("name subsections other than functions are skipped and imports share the index space", module(
        [FUNCTION_IMPORT("env", "a"), TABLE_IMPORT, FUNCTION_IMPORT("env", "b"), MEMORY_IMPORT, GLOBAL_IMPORT], 3,
        subsection(0, text("core")) + subsection(1, name_map([(0, "import_a"), (2, "defined_0"), (4, "defined_2")])) + subsection(2, uleb(0)))),
    ("rust legacy symbols are demangled and plain names stay", module(
        [], 4,
        subsection(1, name_map([
            (0, "_ZN4core3fmt5write17h0123456789abcdefE"),
            (1, "_ZN60_$LT$alloc..string..String$u20$as$u20$core..fmt..Display$GT$3fmt17hdeadbeefdeadbeefE"),
            (2, "memcpy"),
            (3, "_ZN4core3ptr85drop_in_place$LT$std..rt..lang_start$LT$$LP$$RP$$GT$..$u7b$$u7b$closure$u7d$$u7d$$GT$17h1234567890abcdefE"),
        ])))),
]


if __name__ == "__main__":
    if sys.argv[1] == "fixtures":
        rows = []
        for label, data in CASES:
            body = parse(data)
            rows.append({"name": label, "wasmHex": data.hex(), "sidecar": {"version": 1, "core": "fixture.core.wasm", **body}})
        print(json.dumps(rows, indent=2, ensure_ascii=False))
    else:
        print(json.dumps(parse(bytes.fromhex(sys.argv[2]))))
