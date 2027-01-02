from hashlib import sha256
from pathlib import Path
import os
import runpy
import tempfile

ticket = Path(__file__).parent.parent
check = runpy.run_path(str(Path(__file__).with_name('model-proof.py')))['verify_live_source']
with tempfile.TemporaryDirectory(dir=ticket / '🗑️generated') as scratch:
    root = Path(scratch)
    (root / 'present.rs').write_bytes(b'original')
    rows = [('present.rs', sha256(b'original').hexdigest()), ('missing.rs', None)]
    assert check(root, rows) == 2
    for name in ('present.rs', 'missing.rs'):
        (root / name).write_bytes(b'changed')
        try:
            check(root, rows)
        except ValueError as error:
            assert name in str(error)
        else:
            raise AssertionError(f'Install admitted a changed source: {name}')
        if name == 'present.rs':
            (root / name).write_bytes(b'original')
        else:
            (root / name).unlink()
    if os.name != 'nt':
        (root / 'present.rs').unlink()
        (root / 'alternate.rs').write_bytes(b'original')
        (root / 'present.rs').symlink_to('alternate.rs')
        try:
            check(root, rows)
        except ValueError as error:
            assert 'present.rs' in str(error)
        else:
            raise AssertionError('Install admitted a substituted input via symlink')
print('Live source install gate accepts attested files and rejects modified, introduced, and symlinked inputs.')
