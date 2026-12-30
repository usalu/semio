from hashlib import sha256
import importlib.util
from io import BytesIO
import json
from pathlib import Path
import sqlite3

root = Path(__file__).parent
spec = importlib.util.spec_from_file_location('model_proof', root / 'model-proof.py')
proof = importlib.util.module_from_spec(spec)
spec.loader.exec_module(proof)
fixture = json.loads((root / 'model-source.json').read_text(encoding='utf-8'))
names = [fixture[key] for key in ('file', 'sibling', 'missing')]

with sqlite3.connect(':memory:') as oracle:
    oracle.execute('CREATE TABLE snapshot (name TEXT PRIMARY KEY, digest TEXT)')
    oracle.execute('CREATE TABLE model (name TEXT PRIMARY KEY, digest TEXT)')
    for case in fixture['cases']:
        rows = [(name, digest) for name, digest in zip(names, case['snapshot']) if digest is not None]
        manifest = b''.join(f'f\t{name}\t{digest}\t-\n'.encode() for name, digest in rows)
        source = list(zip(names, case['model']))
        oracle.execute('DELETE FROM snapshot')
        oracle.execute('DELETE FROM model')
        oracle.executemany('INSERT INTO snapshot VALUES (?, ?)', rows)
        oracle.executemany('INSERT INTO model VALUES (?, ?)', source)
        differences, = oracle.execute(
            'SELECT COUNT(*) FROM model LEFT JOIN snapshot USING (name) WHERE model.digest IS NOT snapshot.digest'
        ).fetchone()
        assert (differences == 0) == case['matches'], case['name']
        try:
            count = proof.verify_snapshot_source(BytesIO(manifest), sha256(manifest).hexdigest(), source)
        except ValueError:
            assert not case['matches'], case['name']
        else:
            assert case['matches'] and count == len(source), case['name']

good = b''.join(f'f\t{name}\t{fixture[key]}\t-\n'.encode() for name, key in zip(names, ('fileDigest', 'siblingDigest')))
try:
    proof.verify_snapshot_source(BytesIO(good), '0' * 64, [(names[0], fixture['fileDigest'])])
except ValueError:
    pass
else:
    raise AssertionError('Changed checkout identity was accepted')
rows = [[names[0], fixture['fileDigest']], [names[2], None]]
digest = sha256(json.dumps(rows, ensure_ascii=False, separators=(',', ':')).encode()).hexdigest()
receipt = {'sourceTreeDigest': digest}
source = {'schema': 'semio.plugin.component-sources/v1', 'sourceTreeDigest': digest, 'rows': rows}
assert proof.bound_model_source_rows(receipt, source) == rows
source['rows'] = [[names[0], fixture['wrongDigest']], [names[2], None]]
try:
    proof.bound_model_source_rows(receipt, source)
except ValueError:
    pass
else:
    raise AssertionError('Changed source rows were accepted behind an unchanged receipt')
print('Model source custody matches 5 SQLite cases and rejects a changed checkout or source inventory')
