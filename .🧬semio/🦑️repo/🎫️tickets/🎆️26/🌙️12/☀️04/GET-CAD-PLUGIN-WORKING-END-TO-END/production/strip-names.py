"""✂️ Removes the `name` custom section of a core wasm module, so that a build with function names can be profiled and shipped with the same code. usage: strip-names.py <in.wasm> <out.wasm>"""
import sys


def leb(data, at):
    value = shift = 0
    while True:
        byte = data[at]
        at += 1
        value |= (byte & 0x7F) << shift
        shift += 7
        if not byte & 0x80:
            return value, at


def strip(data):
    assert data[:8] == b"\0asm\x01\0\0\0", "not a core module"
    out, at, dropped = [data[:8]], 8, 0
    while at < len(data):
        start = at
        kind = data[at]
        size, body = leb(data, at + 1)
        end = body + size
        assert end <= len(data), "section runs past the end"
        name = b""
        if kind == 0:
            length, text = leb(data, body)
            name = data[text:text + length]
        if name == b"name":
            dropped += end - start
        else:
            out.append(data[start:end])
        at = end
    return b"".join(out), dropped


if __name__ == "__main__":
    source = open(sys.argv[1], "rb").read()
    result, dropped = strip(source)
    open(sys.argv[2], "wb").write(result)
    print(f"{len(source)} to {len(result)} bytes, names {dropped}")
