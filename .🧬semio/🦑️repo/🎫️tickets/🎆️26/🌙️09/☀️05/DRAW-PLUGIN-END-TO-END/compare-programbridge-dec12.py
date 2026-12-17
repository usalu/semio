"""🔎 Compare ProgramBridge journal changes against the native stage without applying them."""
import difflib, hashlib, json, sys, zipfile
from pathlib import Path
root, archive_path, output = map(Path, sys.argv[1:])
store = Path('/Volumes/semio-store/v1/blobs')
stage = root / '.cache/draw-nw'
def digest(b): return hashlib.sha256(b).hexdigest()
def read(path): return path.read_bytes() if path.is_file() else None
def ops(base, other):
    return [x for x in difflib.SequenceMatcher(None, base, other, autojunk=False).get_opcodes() if x[0] != 'equal']
def overlap(a, b):
    for _, i, j, _, _ in a:
        for _, k, l, _, _ in b:
            if i == j == k == l or max(i,k) < min(j,l) or (i == j and k <= i <= l) or (k == l and i <= k <= j): return True
    return False
rows = []
with zipfile.ZipFile(archive_path) as source, zipfile.ZipFile(output, 'x', zipfile.ZIP_DEFLATED) as out:
    assert source.testzip() is None
    events = json.loads(source.read('events.json'))
    for event in events:
        if 'ProgramBridge/' not in event['path']: continue
        path = event['path']; peer = source.read(event['sha256']); assert digest(peer) == event['sha256']
        base = read(store / event['base'][:2] / event['base']); assert base is not None and digest(base) == event['base']
        staged = read(stage / 'tree' / path); live = read(root / path); saved = read(stage / 'base' / path)
        variants = {'peer':peer, 'eventBase':base, 'stage':staged, 'stageBase':saved, 'live':live}
        hashes = {k:digest(v) if v is not None else None for k,v in variants.items()}
        for k,v in variants.items():
            if v is not None and digest(v) not in out.namelist(): out.writestr(digest(v),v)
        comparison = staged if staged is not None else live
        a, b, c = (x.decode().splitlines(keepends=True) for x in (base,peer,comparison))
        po, co = ops(a,b), ops(a,c)
        diff = ''.join(difflib.unified_diff(a,b,fromfile='event-base',tofile='peer'))
        out.writestr('diffs/' + event['sha256'] + '.diff', diff)
        rows.append({'path':path,'hashes':hashes,'comparison':'stage' if staged is not None else 'live','peerChanges':po,'comparisonChanges':co,'overlap':overlap(po,co),'peerDiff':diff})
    out.writestr('manifest.json',json.dumps(rows,ensure_ascii=False,indent=2))
with zipfile.ZipFile(output) as out:
    assert out.testzip() is None
    for n in out.namelist():
        if len(n)==64: assert digest(out.read(n))==n
print(json.dumps(rows,ensure_ascii=False,indent=2))
