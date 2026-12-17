from pathlib import Path
import hashlib, json, mmap

fresh = Path(".cache/b/r/m/components/runs/wLnqi3Y/w/8ad8b32036dfa0e712d1444b/component.wasm")
old = Path(".cache/b/p/m/c/b82d38591ddfa1fa147e2879e9c473f5b2ebe34f7bc5d31049443a1dd48fd3c0/browser/prototype/modules/🖨️raster")
receipt = json.loads((old / "🧾️receipt.json").read_text())

def leb(data, pos):
    value = shift = 0
    for _ in range(5):
        byte = data[pos]; pos += 1
        value |= (byte & 127) << shift
        if byte < 128:
            return value, pos
        shift += 7
    raise ValueError("invalid length")

def encode(value):
    data = bytearray()
    while True:
        byte = value & 127; value >>= 7
        data.append(byte | (128 if value else 0))
        if not value:
            return data

def sections(data, begin=0, end=None):
    end = len(data) if end is None else end
    assert data[begin:begin + 4] == b"\0asm"
    pos = begin + 8
    while pos < end:
        start = pos; kind = data[pos]; length, payload = leb(data, pos + 1)
        pos = payload + length
        assert pos <= end
        yield kind, start, payload, pos
    assert pos == end

def update(digest, data, start, end):
    for pos in range(start, end, 1048576):
        digest.update(data[pos:min(pos + 1048576, end)])

def core_identity(data, begin, end):
    rows = []
    for kind, start, payload, stop in sections(data, begin, end):
        if kind in (10, 11):
            continue
        h = hashlib.sha256(); update(h, data, start, stop)
        rows.append((kind, stop - start, h.hexdigest()))
    return rows

with fresh.open("rb") as file, mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ) as data:
    assert data[:8] == b"\0asm\x0d\0\x01\0"
    cores = [(start, payload, stop) for kind, start, payload, stop in sections(data) if kind == 1]
    assert len(cores) == 3
    reconstructed = hashlib.sha256(); pos = 0; size = len(data); identities = []
    for index, (start, payload, stop) in enumerate(cores):
        name = "semio_hub_raster_component.core" + (str(index + 1) if index else "") + ".wasm"
        path = old / name
        with path.open("rb") as stream, mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as prior:
            assert prior[:8] == data[payload:payload + 8] == b"\0asm\x01\0\0\0"
            update(reconstructed, data, pos, start)
            reconstructed.update(bytes([1])); reconstructed.update(encode(len(prior))); update(reconstructed, prior, 0, len(prior))
            identities.append({"core": name, "freshBytes": stop - payload, "oldBytes": len(prior), "nonCodeDataEqual": core_identity(data, payload, stop) == core_identity(prior, 0, len(prior))})
            size += len(prior) - (stop - payload) + len(encode(len(prior))) - (payload - start - 1)
        pos = stop
    update(reconstructed, data, pos, len(data))
    actual = reconstructed.hexdigest(); expected = receipt["wasmSha256"]
    print(json.dumps({"reconstructedSha256":actual,"receiptSha256":expected,"reconstructedBytes":size,"receiptBytes":receipt["wasmBytes"],"wrapperAndOldCoreReconstructReceipt":actual == expected and size == receipt["wasmBytes"],"cores":identities},indent=2))
