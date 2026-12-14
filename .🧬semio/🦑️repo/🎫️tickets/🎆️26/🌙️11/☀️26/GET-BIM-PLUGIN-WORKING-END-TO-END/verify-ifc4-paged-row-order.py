from pathlib import Path
from hashlib import sha256
import json
import re
import ifcopenshell
root = Path(__file__).parent
capture = json.loads((root / 'ground-bay-history.vectors.json').read_text())['captures'][0]
path = root / capture['path']
data = path.read_bytes()
assert sha256(data).hexdigest() == capture['sha256']
ids = [int(value) for value in re.findall(rb'(?m)^#([0-9]+)=', data)]
model = ifcopenshell.open(str(path))
assert len(ids) == 6052 and len(ids) == len(set(ids))
assert set(ids) == {row.id() for row in model}
assert all(model.by_id(row_id).id() == row_id for row_id in ids)
out = {'capture_sha256': capture['sha256'], 'count': len(ids), 'ids': ids}
(root / '🗑️generated/ifc4-paged-row-order.vectors.json').write_text(json.dumps(out, separators=(',', ':')) + '\n')
print('IfcOpenShell confirmed', len(ids), 'authored IDs; textual order retained')
