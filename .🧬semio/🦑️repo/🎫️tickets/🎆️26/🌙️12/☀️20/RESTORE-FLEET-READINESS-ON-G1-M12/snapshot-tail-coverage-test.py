"""🧪 Exercise cursor classification against scratch-only segment bytes."""

import importlib.util
from pathlib import Path
import tempfile

here = Path(__file__).parent
spec = importlib.util.spec_from_file_location('coverage', here / 'snapshot-tail-coverage.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

with tempfile.TemporaryDirectory(dir=here / '🗑️generated') as temporary:
    root = Path(temporary)
    path = root / 'a' / 'segments' / '000000000001.jsonl'
    path.parent.mkdir(parents=True)
    path.write_bytes(b'one\ntwo\n')
    starts = {'a': {'segment': 1, 'bytes': 4}}
    heads = {'a': ({'segment': 1, 'bytes': 8}, 'digest')}
    assert module.coverage(root, starts, heads)['a'] == 'endpoints-on-line-boundaries'
    assert module.coverage(root, {'a': {'segment': 1, 'bytes': 2}}, heads)['a'].startswith('unproven: cursor splits')
    assert module.coverage(root, {'a': {'segment': 1, 'bytes': 9}}, heads)['a'] == 'snapshot-ahead-of-head'
    assert module.coverage(root, {}, heads)['a'] == 'snapshot-cursor-absent'
    assert module.coverage(root, starts, {})['a'] == 'published-head-absent'
    assert module.coverage(root, {'a': {'segment': 0, 'bytes': 3}}, heads)['a'].startswith('unproven:')
print('six snapshot cursor classification cases passed')
