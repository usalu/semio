"""🧠️ Refuses a Block static site whose core module's shadow stack or memory limits differ from the served site's."""
import gzip
import json
import sys
from pathlib import Path

SERVED = Path("/Users/ueli/Documents/blocks.semio-tech.com")
CORE = "semio_hub_block_component.core.wasm.gz.bin"


def find(value):
    if isinstance(value, dict) and str(value.get("path", "")).endswith(CORE):
        return value
    for child in value.values() if isinstance(value, dict) else value if isinstance(value, list) else []:
        found = find(child)
        if found is not None:
            return found
    return None


def core(site):
    entry = find(json.loads((site / "semio-site.json").read_text()))
    if entry is None:
        raise SystemExit(f"{site} has no core module entry")
    parts = [row["path"] for row in entry.get("parts", [])] or [entry["path"]]
    return gzip.decompress(b"".join((site / part.lstrip("/")).read_bytes() for part in parts))


def number(data, at, signed=False):
    value = shift = 0
    while True:
        byte = data[at]
        at += 1
        value |= (byte & 0x7F) << shift
        shift += 7
        if byte < 0x80:
            return (value - (1 << shift) if signed and byte & 0x40 else value), at


def layout(data):
    at, result = 8, {}
    while at < len(data):
        kind = data[at]
        size, at = number(data, at + 1)
        body = at
        at += size
        if kind == 5:
            count, body = number(data, body)
            flags = data[body]
            minimum, body = number(data, body + 1)
            result["memories"] = count
            result["memoryMinimumPages"] = minimum
            result["memoryMaximumPages"] = number(data, body)[0] if flags & 1 else None
        if kind == 6:
            _, body = number(data, body)
            if data[body : body + 3] != b"\x7f\x01\x41":
                raise SystemExit("the first global is not a mutable i32 stack pointer")
            result["stackPointerInitial"] = number(data, body + 3, True)[0]
    return result


def modules(data):
    """Every core module of a component, nested components included."""
    if data[6:7] == b"\x00":
        return [data]
    at, found = 8, []
    while at < len(data):
        kind = data[at]
        size, at = number(data, at + 1)
        if kind in (1, 4):
            found += modules(data[at : at + size])
        at += size
    return found


def built_core(candidate):
    return max(modules(candidate.read_bytes()), key=len) if candidate.is_file() else core(candidate)


def main(candidate):
    served, built = layout(core(SERVED)), layout(built_core(candidate))
    print("served   ", served)
    print("candidate", built)
    differ = [key for key in ("stackPointerInitial", "memoryMaximumPages") if served.get(key) != built.get(key)]
    print("REFUSED: " + ", ".join(differ) if differ else "guest memory layout matches")
    return 1 if differ else 0


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1])))
