"""🔐 Guard the correction for a duplicate declaration in the playground parser."""

import hashlib
import json
from pathlib import Path
import sys
import zipfile

ticket = Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
path = Path(sys.argv[1])
original = path.read_bytes()
before = hashlib.sha256(original).hexdigest()
assert before == '662372b84eb36cfd72d0a20b7510010306a76ea3a3101c394d44cb554b889d48'
text = original.decode()
declaration = 'export function rootDevPlaygroundPreparedChildV1'
assert text.count(declaration) == 2
start = text.index('/** 🚸️ Derives only the parent-verified retained CAD child selection. */')
end = text.index('/** 🧷️ Projects the exact retained CAD child request', start)
candidate = (text[:start] + text[end:]).encode()
assert candidate.count(declaration.encode()) == 1
metadata = {
    'version': 1, 'id': 'playground-request-dedup-dec12', 'lane': 'agent',
    'title': 'Restore the Playground Request Parser',
    'bases': {str(path): before}, 'deletes': [],
}
with zipfile.ZipFile(generated/'playground-request-dedup-dec12.zip', 'x', zipfile.ZIP_DEFLATED) as stage:
    stage.writestr('stage.json', json.dumps(metadata, ensure_ascii=False))
    stage.writestr('tree/'+str(path), candidate)
(generated/'playground-request-dedup.ts').write_bytes(candidate)
print('staged parser', hashlib.sha256(candidate).hexdigest())
