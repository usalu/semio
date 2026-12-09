import re, sys
OLD = "semio-s-artifact-stdio-json-tests"
NEW = "semio-s-artifact-stdio-json-io"
JSON = "semio-s-artifact-stdio-json"

def blocks(text):
    head, *rest = re.split(r"(?m)^\[\[package\]\]\n", text)
    return head, ["[[package]]\n" + b for b in rest]

def name(block):
    return re.search(r'(?m)^name = "([^"]+)"', block).group(1)

def relock(text):
    head, bs = blocks(text)
    if not any(name(b) == OLD for b in bs) or any(name(b) == NEW for b in bs):
        return text
    out = []
    moved = None
    for b in bs:
        n = name(b)
        if n == OLD:
            moved = b.replace(f'name = "{OLD}"', f'name = "{NEW}"')
            continue
        if n == JSON:
            m = re.search(r"(?s)dependencies = \[\n(.*?)\]\n", b)
            deps = [d.strip() for d in m.group(1).strip().split("\n")]
            deps = sorted(set(d.replace(f'"{OLD}"', f'"{NEW}"') for d in deps), key=lambda d: d.strip('",'))
            b = b[: m.start(1)] + "".join(f" {d}\n" for d in deps) + b[m.end(1):]
        out.append(b)
    names = [name(b) for b in out]
    i = next(i for i, n in enumerate(names) if n > NEW)
    out.insert(i, moved if moved.endswith("\n\n") else moved + "\n")
    return head + "".join(out)


DEV_ONLY_DROPPED = {"blake3", "geojson", "semio-framework-test-fixtures", "semio-framework-trace", "semio-ui-scene"}

def relock_member(text):
    head, bs = blocks(text)
    if any(name(b) == NEW for b in bs):
        return text
    out = []
    io_block = None
    for b in bs:
        n = name(b)
        m = re.search(r"(?s)dependencies = \[\n(.*?)\]\n", b)
        if n == OLD:
            deps = [d.strip() for d in m.group(1).strip().split("\n")]
            io_deps = [d for d in deps if d.strip('",') not in DEV_ONLY_DROPPED]
            io_block = b.replace(f'name = "{OLD}"', f'name = "{NEW}"')
            io_block = io_block[: io_block.index("dependencies = [\n")] + "dependencies = [\n" + "".join(f" {d}\n" for d in io_deps) + "]\n\n"
            all_deps = sorted(set(deps + [f'"{NEW}",']), key=lambda d: d.strip('",'))
            b = b[: m.start(1)] + "".join(f" {d}\n" for d in all_deps) + b[m.end(1):]
        elif n == JSON:
            deps = [d.strip() for d in m.group(1).strip().split("\n")]
            deps = sorted(set(d.replace(f'"{OLD}"', f'"{NEW}"') for d in deps), key=lambda d: d.strip('",'))
            b = b[: m.start(1)] + "".join(f" {d}\n" for d in deps) + b[m.end(1):]
        out.append(b)
    names = [name(b) for b in out]
    i = next(i for i, n in enumerate(names) if n > NEW)
    out.insert(i, io_block)
    return head + "".join(out)

if __name__ == "__main__":
    apply = sys.argv[1] == "--apply"
    for path in [a for a in sys.argv[2:] if not a.startswith('--')]:
        text = open(path, encoding="utf-8").read()
        new = (relock_member if '--member' in sys.argv else relock)(text)
        if new != text:
            print("relocked", path)
            if apply:
                open(path, "w", encoding="utf-8").write(new)
