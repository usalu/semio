"""🧭 Join a component core export to its wasm-ld sidecar without symbol names in the core."""
import hashlib
import json
import re
import sys
from pathlib import Path

component = Path(sys.argv[1]).read_bytes()
mapping = Path(sys.argv[2]).read_text()

def leb(data, pos):
    value = 0
    for shift in range(0, 70, 7):
        if pos >= len(data):
            raise ValueError("truncated integer")
        byte = data[pos]
        pos += 1
        value |= (byte & 127) << shift
        if byte < 128:
            return value, pos
    raise ValueError("oversized integer")

def sections(data, start):
    pos = start
    while pos < len(data):
        kind = data[pos]
        length, body = leb(data, pos + 1)
        end = body + length
        if end > len(data):
            raise ValueError("truncated section")
        yield kind, body, end
        pos = end

def name(data, pos):
    size, pos = leb(data, pos)
    end = pos + size
    if end > len(data):
        raise ValueError("truncated name")
    return data[pos:end].decode(), end

assert component[:8] == b"\0asm\x0d\0\x01\0"
cores = [(body, end) for kind, body, end in sections(component, 8) if kind == 1 and component[body:body + 8] == b"\0asm\x01\0\0\0"]
matches = []
for ordinal, (start, end) in enumerate(cores):
    core = component[start:end]
    exports = []
    code = None
    for kind, body, limit in sections(core, 8):
        if kind == 2:
            count, _ = leb(core, body)
            assert count == 0, "probe does not handle imported functions"
        if kind == 7:
            count, pos = leb(core, body)
            for _ in range(count):
                label, pos = name(core, pos)
                ty = core[pos]
                index, pos = leb(core, pos + 1)
                exports.append((label, ty, index))
        if kind == 10:
            count, pos = leb(core, body)
            offsets = []
            for _ in range(count):
                length, content = leb(core, pos)
                offsets.append((pos, content, length))
                pos = content + length
            code = offsets
    for label, ty, index in exports:
        if label == "semio_pdf_sample" and ty == 0:
            matches.append({"coreOrdinal": ordinal, "coreStart": start, "functionIndex": index, "codeBodies": code})

assert len(matches) == 1
match = matches[0]
assert match["functionIndex"] == 0, "probe assumes no imported function precedes export"
assert match["codeBodies"] is not None
body_start, instruction_start, length = match.pop("codeBodies")[0]
line = next(line for line in mapping.splitlines() if re.search(r"\ssemio_pdf_sample$", line))
fields = line.split()
map_offset, map_size = int(fields[1], 16), int(fields[2], 16)
code_line = next(line for line in mapping.splitlines() if line.split()[-1:] == ["CODE"])
map_code = int(code_line.split()[1], 16)
core_start, core_end = cores[match["coreOrdinal"]]
core_code = next(body for kind, body, _ in sections(component[core_start:core_end], 8) if kind == 10)
assert map_offset - map_code == body_start - core_code and map_size == instruction_start - body_start + length, (map_offset, map_code, body_start, core_code, map_size, length)
match.update({"componentSha256": hashlib.sha256(component).hexdigest(), "mapSha256": hashlib.sha256(mapping.encode()).hexdigest(), "mapCodeOffset": map_code, "coreCodeOffset": core_code, "mapOffset": map_offset, "mapSize": map_size, "bodyPrefixOffset": body_start, "bodyContentOffset": instruction_start, "bodyLength": length})
assert match == json.loads(Path(__file__).with_name("pdf-map-join-fixture.json").read_text())
print(json.dumps(match, indent=2))
