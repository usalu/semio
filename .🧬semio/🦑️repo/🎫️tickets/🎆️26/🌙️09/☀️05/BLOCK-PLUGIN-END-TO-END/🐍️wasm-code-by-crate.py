"""📊️ Sums the code bytes of the largest core module of a component by the Rust crate named in each function's symbol."""
import mmap, re, sys
from collections import Counter

sys.setrecursionlimit(100)


def number(d, at):
    value = shift = 0
    while True:
        byte = d[at]
        at += 1
        value |= (byte & 0x7F) << shift
        shift += 7
        if byte < 0x80:
            return value, at


def sections(d, start, end):
    at = start + 8
    while at < end:
        kind = d[at]
        size, body = number(d, at + 1)
        yield kind, body, body + size
        at = body + size


def cores(d, start, end):
    if d[start + 6] == 0:
        yield start, end
        return
    for kind, a, b in sections(d, start, end):
        if kind in (1, 4):
            yield from cores(d, a, b)


def crate(symbol):
    if symbol.startswith("_R"):
        found = re.search(r"C(?:s[0-9a-zA-Z]*_)?(\d+)_?", symbol)
        if found:
            at, size = found.end(), int(found.group(1))
            return symbol[at : at + size]
    if symbol.startswith("_ZN"):
        found = re.match(r"_ZN(\d+)", symbol)
        if found:
            part = symbol[found.end() : found.end() + int(found.group(1))]
            inner = re.search(r"([a-z][a-z0-9_]{3,})\.\.", part)
            return inner.group(1) if part.startswith("_$") and inner else part
    head = re.match(r"<?(?:&(?:mut )?)?([a-z][a-z0-9_]*)::", symbol)
    return head.group(1) if head else "(other)"


with open(sys.argv[1], "rb") as file:
    d = mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ)
    start, end = max(cores(d, 0, len(d)), key=lambda r: r[1] - r[0])
    imported, sizes, names = 0, [], {}
    for kind, a, b in sections(d, start, end):
        if kind == 2:
            count, at = number(d, a)
            for _ in range(count):
                for _ in range(2):
                    size, at = number(d, at)
                    at += size
                what = d[at]
                at += 1
                if what == 0:
                    _, at = number(d, at)
                    imported += 1
                elif what == 1:
                    flags = d[at + 1]
                    _, at = number(d, at + 2)
                    if flags & 1:
                        _, at = number(d, at)
                elif what == 2:
                    flags = d[at]
                    _, at = number(d, at + 1)
                    if flags & 1:
                        _, at = number(d, at)
                else:
                    at += 2
        if kind == 10:
            count, at = number(d, a)
            for _ in range(count):
                size, at = number(d, at)
                sizes.append(size)
                at += size
        if kind == 0:
            length, at = number(d, a)
            if d[at : at + length] == b"name":
                at += length
                while at < b:
                    sub = d[at]
                    size, at = number(d, at + 1)
                    if sub == 1:
                        count, cursor = number(d, at)
                        for _ in range(count):
                            index, cursor = number(d, cursor)
                            length, cursor = number(d, cursor)
                            names[index] = d[cursor : cursor + length].decode(errors="replace")
                            cursor += length
                    at += size
total = Counter()
for position, size in enumerate(sizes):
    total[crate(names.get(position + imported, ""))] += size
print(f"code {sum(sizes)} bytes in {len(sizes)} functions, {len(names)} named")
for name, size in total.most_common(int(sys.argv[2]) if len(sys.argv) > 2 else 40):
    print(f"{size / 1e6:8.2f} MB  {name}")
groups = Counter()
for name, size in total.items():
    found = re.match(r"semio_s_artifact_stdio_([a-z0-9]+)", name)
    groups["stdio " + found.group(1) if found else "framework/os" if name.startswith("semio_") and "block" not in name else "block" if "block" in name else "other"] += size
print("\nby format and area")
for name, size in groups.most_common(30):
    print(f"{size / 1e6:8.2f} MB  {name}")
