from hashlib import sha256
import json
from pathlib import Path
import re
import sys

MODEL_CRATE = '🌎️hub/🧩️compositions/🪺️nest/🧩️component/📦️packages/🦀️rust'

def digest_file(path):
    digest = sha256()
    with path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            digest.update(chunk)
    return digest.hexdigest()

def bound_model_source_rows(receipt, sources):
    rows = sources['rows']
    digest = sha256(json.dumps(rows, ensure_ascii=False, separators=(',', ':')).encode()).hexdigest()
    if sources.get('schema') != 'semio.plugin.component-sources/v1' or any(
        observed != digest for observed in (receipt['sourceTreeDigest'], sources['sourceTreeDigest'])
    ):
        raise ValueError('Model source evidence disagrees with the receipt')
    return rows

def verify_snapshot_source(manifest, expected_checkout, source_rows):
    expected = dict(source_rows)
    if len(expected) != len(source_rows):
        raise ValueError('The managed model repeats a source identity')
    for name, digest in expected.items():
        if not name or Path(name).is_absolute() or '..' in Path(name).parts:
            raise ValueError(f'Unexpected model source path {name}')
        if digest is not None and re.fullmatch(r'[0-9a-f]{64}', digest) is None:
            raise ValueError(f'Unexpected model source digest for {name}')
    observed = {}
    manifest_hash = sha256()
    for line in manifest:
        manifest_hash.update(line)
        kind, name, content, *_ = line.decode('utf-8').rstrip('\n').split('\t', 3)
        if name in expected:
            if name in observed:
                raise ValueError(f'The checkout repeats the source identity {name}')
            observed[name] = content if kind == 'f' else (kind, content)
    if manifest_hash.hexdigest() != expected_checkout:
        raise ValueError('The checkout manifest does not have the accepted digest')
    mismatches = [name for name, digest in expected.items() if observed.get(name) != digest]
    if mismatches:
        raise ValueError(f'The held model source differs from the accepted checkout at {len(mismatches)} paths: ' +
                         ', '.join(mismatches[:5]))
    return len(expected)

def verify_live_source(workspace, source_rows):
    workspace = workspace.resolve(strict=True)
    stale = []
    for name, digest in source_rows:
        relative = Path(name)
        if not name or relative.is_absolute() or '..' in relative.parts:
            raise ValueError(f'Unexpected model source path {name}')
        path = workspace / relative
        if path.resolve() != path or (digest is None and path.exists()):
            stale.append(name)
        elif digest is not None and (not path.is_file() or digest_file(path) != digest):
            stale.append(name)
    if stale:
        raise ValueError(f'The accepted model is stale at {len(stale)} live source paths: ' + ', '.join(stale[:5]))
    return len(source_rows)


def select_model(products, snapshot, expected_checkout, source_paths):
    if re.fullmatch(r'[0-9a-f]{64}', expected_checkout) is None:
        raise ValueError('An accepted checkout digest is required')
    snapshot_info = json.loads((snapshot / '.snapshot.json').read_text(encoding='utf-8'))
    if snapshot_info['digest'] != expected_checkout:
        raise ValueError('The selected checkout does not have the accepted digest')
    key = sha256(MODEL_CRATE.encode()).hexdigest()[:24]
    model = products / 'browser' / 'release' / 'component-models' / key
    head = model / 'head.json'
    head_bytes = head.read_bytes()
    generation = json.loads(head_bytes)['generation']
    if re.fullmatch(r'[0-9a-f]{24}', generation) is None:
        raise ValueError('Invalid managed model generation')
    location = model / generation
    receipt = json.loads((location / '🧾️receipt.json').read_text(encoding='utf-8'))
    if (receipt['pluginId'], receipt['profile'], receipt['target']) != ('nest', 'release', 'wasm32-wasip2'):
        raise ValueError('Unexpected managed model owner, profile, or target')
    source = json.loads((location / '🧾️sources.json').read_text(encoding='utf-8'))
    source_rows = bound_model_source_rows(receipt, source)
    with (snapshot / '.snapshot.rows').open('rb') as manifest:
        source_count = verify_snapshot_source(manifest, expected_checkout, source_rows)
    rows = dict(source_rows)
    for name in source_paths:
        path = (snapshot / name).resolve(strict=True)
        if not path.is_relative_to(snapshot) or rows.get(name) != digest_file(path):
            raise ValueError(f'The managed model does not attest the captured source {name}')
    wasm = location / '📦️component.wasm'
    if wasm.stat().st_size != receipt['wasmBytes'] or digest_file(wasm) != receipt['wasmSha256']:
        raise ValueError('Managed model WASM disagrees with the receipt')
    if head.read_bytes() != head_bytes:
        raise ValueError('The managed model generation changed while being checked')
    return {
        'checkoutDigest': expected_checkout,
        'generation': generation,
        'sourceTreeDigest': receipt['sourceTreeDigest'],
        'wasmSha256': receipt['wasmSha256'],
        'receipt': str(location / '🧾️receipt.json'),
        'sourceRows': source_count,
    }

def main(args):
    if len(args) < 4:
        raise SystemExit('Usage: model-proof.py PRODUCTS SNAPSHOT CHECKOUT_DIGEST REQUIRED_SOURCE [REQUIRED_SOURCE ...]')
    products, snapshot = (Path(arg).resolve(strict=True) for arg in args[:2])
    try:
        proof = select_model(products, snapshot, args[2], args[3:])
    except (OSError, KeyError, ValueError) as error:
        raise SystemExit(str(error))
    print(json.dumps(proof))

if __name__ == '__main__':
    main(sys.argv[1:])
