"""✂️ Removes the name sections from every core module of a component, so that function indices stay those of the named build. Usage: python3 -I strip-names.py <component.wasm> <output.wasm>"""
import sys
data = memoryview(open(sys.argv[1], "rb").read())
def leb(at):
    value = shift = 0
    while True:
        byte = data[at]; at += 1; value |= (byte & 127) << shift; shift += 7
        if byte < 128: return value, at
def number(value):
    out = bytearray()
    while True:
        byte = value & 127; value >>= 7
        out.append(byte | (128 if value else 0))
        if not value: return bytes(out)
def sections(start, end, core):
    parts, at = [data[start:start + 8]], start + 8
    while at < end:
        kind = data[at]; size, body = leb(at + 1); stop = body + size
        if kind == 1 and not core:
            inner = b"".join(sections(body, stop, True)); parts += [b"\x01", number(len(inner)), inner]
        elif not (kind == 0 and core and bytes(data[leb(body)[1]:leb(body)[1] + 4]) == b"name"): parts.append(data[at:stop])
        at = stop
    return parts
with open(sys.argv[2], "wb") as out: out.writelines(sections(0, len(data), False))
