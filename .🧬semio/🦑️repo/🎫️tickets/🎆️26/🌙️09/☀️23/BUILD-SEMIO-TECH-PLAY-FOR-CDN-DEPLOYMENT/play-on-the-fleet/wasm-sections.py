"""🔬️ Says what fills a WebAssembly file: the size of each section of the component and of the core modules inside it, the largest functions, functions that are there more than once,, and what is left after gzip. Reads the file as text of the format only, runs nothing. Usage: python3 -I wasm-sections.py <file.wasm> [--gzip]
https://webassembly.github.io/spec/core/binary/modules.html"""
import collections, re, sys, zlib

CORE = ["custom", "type", "import", "function", "table", "memory", "global", "export", "start", "element", "code", "data", "data count", "tag"]
PART = ["custom", "core module", "core instance", "core type", "component", "instance", "alias", "type", "canon", "start", "import", "export", "value"]
data = memoryview(open(sys.argv[1], "rb").read())


def number(at):
    value = shift = 0
    while True:
        byte = data[at]
        at += 1
        value |= (byte & 127) << shift
        shift += 7
        if byte < 128:
            return value, at


def walk(start, end, depth):
    names = PART if data[start + 6] else CORE
    at = start + 8
    while at < end:
        kind = data[at]
        size, body = number(at + 1)
        label = names[kind] if kind < len(names) else str(kind)
        if kind == 0:
            length, text = number(body)
            label += " " + bytes(data[text:text + length]).decode("utf8", "replace")
        if size > 100_000:
            print("  " * depth + f"{label}: {size / 1e6:.2f} MB")
        if names is PART and kind in (1, 4):
            walk(body, body + size, depth + 1)
        elif names is CORE and kind == 10 and size > 1_000_000:
            count, spot = number(body)
            sizes, bodies = [], collections.Counter()
            for _ in range(count):
                length, spot = number(spot)
                sizes.append(length)
                bodies[bytes(data[spot:spot + length])] += 1
                spot += length
            sizes.sort(reverse=True)
            print("  " * depth + f"  {count} functions, largest {sizes[:6]}, the largest 1,000 make {sum(sizes[:1000]) / 1e6:.1f} MB, half of the code is in {next(i for i in range(count) if sum(sizes[:i]) * 2 >= sum(sizes))}")
            print("  " * depth + f"  the same function more than once: {count - len(bodies)} copies, {sum(len(text) * (times - 1) for text, times in bodies.items()) / 1e6:.1f} MB")
            small = sum(1 for size in sizes if size < 200)
            print("  " * depth + f"  {small} functions below 200 bytes, {sum(size for size in sizes if size < 200) / 1e6:.1f} MB; 200 to 2,000 bytes {sum(size for size in sizes if 200 <= size < 2000) / 1e6:.1f} MB; above {sum(size for size in sizes if size >= 2000) / 1e6:.1f} MB")
        elif names is CORE and kind == 11 and size > 1_000_000:
            part = bytes(data[body:body + size])
            print("  " * depth + f"  zero bytes {part.count(0) / 1e6:.1f} MB")
        at = body + size


print(f"{len(data) / 1e6:.2f} MB")
walk(0, len(data), 0)
if "--gzip" in sys.argv:
    print(f"gzip: {len(zlib.compress(data, 6)) / 1e6:.2f} MB")
