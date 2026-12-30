"""📏️ Attributes the code bytes of a wasm module or component that keeps its name section: attribute-names.py <file.wasm> [rows].
Prints totals, then code per crate (the first path segment of each function name; `<T as Trait>` counts for T), per generic family and the largest functions."""
import collections, re, sys


def leb(data, at):
    value = shift = 0
    while True:
        byte = data[at]
        at += 1
        value |= (byte & 127) << shift
        shift += 7
        if byte < 128:
            return value, at


def imported_functions(data, at):
    count, at = leb(data, at)
    functions = 0
    for _ in range(count):
        for _ in range(2):
            length, at = leb(data, at)
            at += length
        tag = data[at]
        at += 1
        if tag == 0:
            _, at = leb(data, at)
            functions += 1
        elif tag == 3:
            at += 2
        elif tag == 4:
            _, at = leb(data, at + 1)
        else:
            if tag == 1:
                at += 1
            flags = data[at]
            _, at = leb(data, at + 1)
            if flags & 1:
                _, at = leb(data, at)
    return functions


def modules(data, start, end):
    """Yields (body sizes, names, imported functions) of every core module at any component nesting depth."""
    layer = data[start + 6]
    at, bodies, names, imported = start + 8, [], {}, 0
    while at < end:
        kind = data[at]
        size, body = leb(data, at + 1)
        at = body + size
        if layer:
            if kind in (1, 4):
                yield from modules(data, body, body + size)
        elif kind == 2:
            imported = imported_functions(data, body)
        elif kind == 10:
            count, cursor = leb(data, body)
            for _ in range(count):
                length, cursor = leb(data, cursor)
                bodies.append(length)
                cursor += length
        elif kind == 0:
            length, cursor = leb(data, body)
            if data[cursor:cursor + length] != b"name":
                continue
            cursor += length
            while cursor < at:
                subsection = data[cursor]
                extent, cursor = leb(data, cursor + 1)
                if subsection == 1:
                    count, row = leb(data, cursor)
                    for _ in range(count):
                        index, row = leb(data, row)
                        length, row = leb(data, row)
                        names[index] = data[row:row + length].decode("utf8", "replace")
                        row += length
                cursor += extent
    if not layer:
        yield bodies, names, imported


def crate(name):
    text = name
    while text.startswith(("<", "&", "dyn ", "mut ")):
        text = text[4:] if text.startswith(("dyn ", "mut ")) else text[1:]
    head = re.match(r"([A-Za-z_][A-Za-z0-9_]*)(?:\[[0-9a-f]+\])?::", text)
    return head.group(1) if head else "(unqualified)"


def family(name):
    """Drops generic arguments and keeps qualified paths: `<a::B<C> as d::E>::f` reads `<a::B as d::E>::f`."""
    opened, out = [], []
    for at, char in enumerate(name):
        if char == ">" and opened and name[at - 1] != "-":
            if opened.pop():
                continue
        elif char == "<":
            generic = at > 0 and (name[at - 1].isalnum() or name[at - 1] in "_:")
            opened.append(generic)
            if generic:
                continue
        if not any(opened):
            out.append(char)
    return re.sub(r"::(h[0-9a-f]{16})?$", "", "".join(out).replace("::::", "::"))


def main(path, rows=40):
    data = open(path, "rb").read()
    crates, families, largest = collections.Counter(), collections.defaultdict(lambda: [0, 0]), []
    total = count = unnamed = 0
    for bodies, names, imported in modules(data, 0, len(data)):
        for index, size in enumerate(bodies):
            name = names.get(index + imported)
            total += size
            count += 1
            if name is None:
                unnamed += size
                continue
            crates[crate(name)] += size
            row = families[family(name)]
            row[0] += size
            row[1] += 1
            largest.append((size, name))
    print(f"file {len(data)} bytes, {count} functions, code {total} bytes, unnamed {unnamed} bytes")
    print("-- code by crate")
    for name, size in crates.most_common(rows):
        print(f"{size:>12} {100 * size / max(total, 1):5.1f}% {name}")
    print("-- code by generic family (bytes, instances)")
    for name, (size, instances) in sorted(families.items(), key=lambda item: -item[1][0])[:rows]:
        print(f"{size:>12} {instances:>6} {name[:200]}")
    print("-- largest functions")
    for size, name in sorted(largest, reverse=True)[:rows]:
        print(f"{size:>12} {name[:200]}")


if __name__ == "__main__":
    main(sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 40)
