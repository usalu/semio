from pathlib import Path, PurePosixPath
import hashlib
import json
import re
import sys
import time

log = Path(sys.argv[1]).resolve(strict=True)
products = Path('.cache/b/p/m').resolve(strict=True)
owner = Path('browser/prototype/component-models/76f9c4358ca90be0d3e5e166')
authored_descriptor = Path('🌎️hub/🧩️compositions/🖨️raster/🧩️component')
log_status = log.stat()
start = getattr(log_status, "st_birthtime", log_status.st_mtime)
deadline = time.monotonic() + 10800

def sha(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def verify(root, generation):
    model = products / owner / generation
    raw = model / '📦️component.wasm'
    receipt = json.loads((model / '🧾️receipt.json').read_text())
    manifest = json.loads((model / '🧾️sources.json').read_text())
    assert (receipt['pluginId'], receipt['profile'], receipt['target']) == ('raster', 'prototype', 'wasm32-wasip2')
    assert receipt['wasmBytes'] == raw.stat().st_size
    with raw.open('rb') as stream:
        assert stream.read(8) == bytes.fromhex('0061736d0d000100')
    assert receipt['wasmSha256'] == sha(raw)
    for name in ('🔣️.json', '🛂️.descriptor.semio'):
        assert sha(model / name) == sha(root / authored_descriptor / name), name
    assert receipt['semanticDescriptorSha256'] == sha(model / '🛂️.descriptor.semio')
    assert receipt['sourceTreeDigest'] == manifest['sourceTreeDigest']
    seen = set()
    mismatches = []
    for path, digest in manifest['rows']:
        logical = PurePosixPath(path)
        assert not logical.is_absolute() and str(logical) == path and '..' not in logical.parts and '\\' not in path, path
        assert not path.startswith('.cache/w/') and path not in seen, path
        seen.add(path)
        actual = root / path
        assert actual.resolve().is_relative_to(root), path
        observed = sha(actual) if actual.is_file() else None
        if observed != digest:
            mismatches.append(path)
    assert not mismatches, mismatches[:20]
    return (generation, receipt['wasmSha256'], receipt['sourceTreeDigest'], len(seen))

capture_line = re.compile(r'^\[snapshot\] (?:source root|run source) (.*?) digest ([0-9a-f]{64})\b')
captures = []
position = 0
while time.monotonic() < deadline:
    with log.open(errors='replace') as stream:
        stream.seek(position)
        while True:
            position = stream.tell()
            line = stream.readline()
            if not line.endswith('\n'):
                break
            match = capture_line.match(line)
            if match:
                captures.append((Path(match[1]), match[2]))
    head = products / owner / 'head.json'
    if captures and head.is_file() and head.stat().st_mtime >= start:
        raw = head.read_bytes()
        generation = json.loads(raw)['generation']
        assert re.fullmatch(r'[0-9a-f]{24}', generation)
        root, source_cut_digest = captures[-1]
        assert root.is_dir()
        result = verify(root.resolve(strict=True), generation)
        assert head.read_bytes() == raw
        print(json.dumps({'generation': result[0], 'wasmSha256': result[1], 'sourceTreeDigest': result[2], 'sourceRows': result[3], 'heldSourceCut': source_cut_digest}, ensure_ascii=False))
        break
    time.sleep(8)
else:
    raise TimeoutError('No fresh managed Raster model appeared')
