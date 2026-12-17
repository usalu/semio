from pathlib import Path
from decimal import Decimal
import hashlib, json

root = Path(__file__).parent
candidates = json.loads((root / '🗑️generated/din18599-candidates.json').read_text())
allowed = {'thermalBridgeCorrection', 'airTreatmentEvidence', 'fanSchedule'}

def compare(old, new, path=''):
    if isinstance(old, dict):
        assert isinstance(new, dict) and old.keys() <= new.keys(), path
        for k in new.keys() - old.keys():
            assert k in allowed and new[k] is None, (path, k, new[k])
        for k in old: compare(old[k], new[k], path + '/' + k)
    elif isinstance(old, list):
        assert isinstance(new, list) and len(old) == len(new), path
        for i, (a, b) in enumerate(zip(old, new)): compare(a, b, path + '/' + str(i))
    else:
        assert type(old) is type(new) and old == new, (path, old, new)

for row in candidates:
    raw = Path(row['path']).read_bytes()
    assert hashlib.sha256(raw).hexdigest() == row['sha256'], row['path']
    old = json.loads(raw, parse_float=Decimal, parse_int=Decimal)
    new = json.loads(row['text'], parse_float=Decimal, parse_int=Decimal)
    compare(old, new)
print(len(candidates), 'hash-guarded candidates preserve every value; added fields are permitted nulls')
