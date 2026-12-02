"""🧊 Verify the staged CAD core has the canonical wasm32-wasip2 shadow stack and memory cap."""

import argparse
import mmap
import tomllib
from pathlib import Path


PAGE_BYTES = 65536


def leb(binary, offset):
    value = shift = 0
    while True:
        byte = binary[offset]
        offset += 1
        value |= (byte & 127) << shift
        if byte < 128:
            return value, offset
        shift += 7


def core_layout(core):
    with core.open("rb") as source, mmap.mmap(source.fileno(), 0, access=mmap.ACCESS_READ) as binary:
        assert binary[:8] == b"\0asm\x01\0\0\0"
        offset = 8
        stack = memory = None
        while offset < len(binary):
            section = binary[offset]
            extent, start = leb(binary, offset + 1)
            offset = start + extent
            if section == 5:
                count, cursor = leb(binary, start)
                assert count == 1
                flags, cursor = leb(binary, cursor)
                _, cursor = leb(binary, cursor)
                if flags & 1:
                    memory = leb(binary, cursor)[0] * PAGE_BYTES
            if section == 6:
                count, cursor = leb(binary, start)
                assert count and binary[cursor:cursor + 3] == b"\x7f\x01\x41"
                stack = leb(binary, cursor + 3)[0]
                break
    return stack, memory


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("core", type=Path)
    parser.add_argument("cargo_config", type=Path)
    args = parser.parse_args()
    flags = tomllib.loads(args.cargo_config.read_text())["target"]["wasm32-wasip2"]["rustflags"]
    target = lambda prefix: int(next(flag.removeprefix(prefix) for flag in flags if flag.startswith(prefix)))
    expected_stack = target("link-arg=-zstack-size=")
    expected_memory = target("link-arg=--max-memory=")
    stack, memory = core_layout(args.core)
    print(f"CAD core shadow stack {stack} bytes (canonical {expected_stack}), memory maximum {memory} bytes (canonical {expected_memory})")
    return 0 if (stack, memory) == (expected_stack, expected_memory) else 3


if __name__ == "__main__":
    raise SystemExit(main())
