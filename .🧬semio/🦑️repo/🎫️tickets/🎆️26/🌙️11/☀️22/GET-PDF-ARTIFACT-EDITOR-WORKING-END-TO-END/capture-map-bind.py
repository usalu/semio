import hashlib, json, os, pathlib, re, sys

TARGET = 'semio_hub_stdio_pdf_1_7_editor_prototype_component'
PACKAGE = 'semio-hub-stdio-pdf-1-7-editor-prototype-component'
TICKET = pathlib.Path(__file__).resolve().parent

def digest(path):
    h = hashlib.sha256()
    with open(path, 'rb') as f:
        while part := f.read(262144): h.update(part)
    return h.hexdigest()

def same_stat(a, b):
    return (a.st_dev,a.st_ino,a.st_size,a.st_mtime_ns) == (b.st_dev,b.st_ino,b.st_size,b.st_mtime_ns)

def main():
    if len(sys.argv) != 4: raise SystemExit('usage: capture-map-bind.py CAPTURE_JSON UNIQUE_TICKET_MAP OUTPUT_JSON')
    capture_path, map_path, output_path = map(lambda s: pathlib.Path(s).resolve(), sys.argv[1:])
    generated = (TICKET / '🗑️generated').resolve()
    if not map_path.is_relative_to(generated) or not output_path.is_relative_to(generated): raise ValueError('map and output must be within this ticket generated directory')
    if map_path == output_path: raise ValueError('output cannot replace map')
    capture = json.loads(capture_path.read_text())
    if capture.get('schema') != 'semio.cargo.capture/v1' or capture.get('exit',{}).get('status') != 0: raise ValueError('capture absent, invalid or unsuccessful')
    ref = capture['receipt']; receipt_path = pathlib.Path(ref['path']).resolve()
    if digest(receipt_path) != ref['sha256']: raise ValueError('capture receipt digest mismatch')
    receipt = json.loads(receipt_path.read_text())
    if receipt.get('schema') != 'semio.cargo.provenance-receipt/v1' or receipt.get('status') != 0 or receipt.get('cancelled'): raise ValueError('receipt invalid or unsuccessful')
    if capture['command'] != receipt['args']: raise ValueError('capture and receipt commands differ')
    flag = 'link-arg=--Map=' + str(map_path)
    has_flag = lambda arg: re.search(re.escape(flag) + r'''(?=$|[\s"',]])''', arg) is not None
    if not any(has_flag(arg) for arg in capture['command']): raise ValueError('capture command does not request this map')
    matches = [u for u in capture['graph']['units'] if u.get('packageName') == PACKAGE and u.get('name') == TARGET]
    if len(matches) != 1: raise ValueError('target compiler unit is absent or ambiguous')
    if not any(has_flag(a) for a in matches[0].get('compilerFlags',[]) + matches[0].get('compilerArguments',[])): raise ValueError('target compiler unit did not receive map flag')
    units = [u for u in receipt['units'] if u.get('message',{}).get('target',{}).get('name') == TARGET and u['message'].get('reason') == 'compiler-artifact']
    if len(units) != 1 or units[0]['message'].get('fresh') is not False: raise ValueError('target artifact absent, ambiguous or reused')
    u = units[0]
    paths = [pathlib.Path(x).resolve() for x in u['message'].get('filenames',[]) if x.endswith('.wasm')]
    artifacts = [(pathlib.Path(receipt['strings'][a['path']]).resolve(),a['sha256']) for a in u.get('artifacts',[]) if receipt['strings'][a['path']].endswith('.wasm')]
    if len(paths) != 1 or len(artifacts) != 1 or paths[0] != artifacts[0][0]: raise ValueError('target receipt artifact is absent or ambiguous')
    raw, expected = artifacts[0]
    if digest(raw) != expected: raise ValueError('raw component digest does not match receipt')
    before = map_path.stat()
    if before.st_size == 0: raise ValueError('empty map')
    map_sha = digest(map_path); after = map_path.stat()
    if not same_stat(before, after): raise ValueError('map changed during hashing')
    seen_ms = u['observedAtMs']
    map_ms = before.st_mtime_ns // 1000000
    if not (seen_ms - 3600000 <= map_ms <= seen_ms + 2000): raise ValueError('map timestamp outside target artifact observation window')
    binding = {'componentSha256':expected,'mapSha256':map_sha,'coreOrdinal':0,'componentPath':str(raw),'mapPath':str(map_path),'captureSha256':digest(capture_path),'receiptSha256':ref['sha256'],'mapObservedMtimeNs':before.st_mtime_ns,'provenance':'target compiler flag and observed timestamp; map itself is not receipt-attested'}
    with open(output_path, 'x') as out: json.dump(binding,out,indent=2); out.write('\n')
    print(json.dumps(binding,indent=2))

if __name__ == '__main__': main()
