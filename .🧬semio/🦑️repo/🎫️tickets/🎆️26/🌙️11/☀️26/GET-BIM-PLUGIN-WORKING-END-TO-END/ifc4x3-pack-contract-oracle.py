import hashlib, json, sys, zlib
from pathlib import Path

fixture = json.loads(Path(__file__).with_name('ifc4x3-pack-contract-fixture.json').read_text())
root = Path(sys.argv[1]) / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema'
catalog = root / '📚️catalog'
manifest = json.loads((catalog / 'source.json').read_text())
metadata = json.loads((catalog / '🔣️.json').read_text())
sha = lambda b: hashlib.sha256(b).hexdigest()
assert sha((catalog / 'IFC4X3_ADD2.exp').read_bytes()) == fixture['source']['sha256']
for key in ('schema', 'version', 'source', 'validation'):
    assert manifest[key] == metadata[key] == fixture[key], key
assert {key: len(metadata[key]) for key in fixture['counts']} == fixture['counts']
assert sha((catalog / 'catalog.ifcpack').read_bytes()) == fixture['catalogPackSha256']
program_bytes = (root / '⚖️validation/🌳️express/program.json').read_bytes()
packed = (root / '⚖️validation/🌳️express/program.ifcj').read_bytes()
assert sha(program_bytes) == fixture['program']['jsonSha256']
assert sha(packed) == fixture['program']['packSha256']
expected = json.loads(program_bytes)
payload = zlib.decompress(packed, -15)
index = 0
def take(n):
    global index
    if n < 0 or index + n > len(payload): raise ValueError('truncated')
    result = payload[index:index+n]; index += n
    return result
def number():
    result = 0
    for shift in range(0, 56, 7):
        byte = take(1)[0]; result |= (byte & 127) << shift
        if byte < 128: return result
    raise ValueError('integer overflow')
assert take(5) == b'IFCJ\x01'
strings = [take(number()).decode('utf-8') for _ in range(number())]
def read(depth=0):
    if depth > 512: raise ValueError('depth')
    tag = take(1)[0]
    if tag == 0: return None
    if tag == 1: return False
    if tag == 2: return True
    if tag == 3: return number()
    if tag == 4: return -number()-1
    if tag == 5: return strings[number()]
    if tag == 6: return [read(depth+1) for _ in range(number())]
    if tag == 7:
        obj = {}
        for _ in range(number()):
            key = strings[number()]
            if key in obj: raise ValueError('duplicate key')
            obj[key] = read(depth+1)
        return obj
    raise ValueError('tag')
def same(a,b):
    if type(a) is not type(b): return False
    if isinstance(a,dict): return list(a) == list(b) and all(same(a[k],b[k]) for k in a)
    if isinstance(a,list): return len(a) == len(b) and all(same(x,y) for x,y in zip(a,b))
    return a == b
actual = read()
assert index == len(payload)
assert same(actual, expected), 'IFCJ and program JSON differ'
assert actual['schema'] == fixture['program']['schema']
assert {key:len(actual[key]) for key in fixture['program']['counts']} == fixture['program']['counts']
print(json.dumps({'schema':actual['schema'],'programCounts':fixture['program']['counts'],'ifcjBytes':len(packed),'ifcjPayloadBytes':len(payload),'ifcjStrings':len(strings),'structural':metadata['validation']['structural'],'sourceSha256':fixture['source']['sha256']},sort_keys=True))
