"""🧪 Exercise the exact staged device accounting with a controllable queue callback."""

import hashlib
import json
import sqlite3
from pathlib import Path
import subprocess
import sys
import zipfile

ticket = Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
stage = generated / 'wgpu-attachment-memory-dec13.zip'
out = generated / 'gam'
out.mkdir(exist_ok=True)
with zipfile.ZipFile(stage) as archive:
    manifest = json.loads(archive.read('stage.json'))
    modules = []
    for suffix in ('/🎟️attachment-memory/🦀️.rs', '/🎟️attachment-memory/🧷️lease.rs'):
        key, = [name for name in manifest['bases'] if name.endswith(suffix)]
        assert manifest['bases'][key] is None
        modules.append(archive.read('tree/' + key).decode())
source = '\n'.join(f'mod {name} {{\n{body}\n}}' for name, body in zip(('attachment_memory', 'attachment_memory_lease'), modules, strict=True))
fixture = json.loads((ticket / 'wgpu-attachment-memory-cases-dec13.json').read_text())
steps = fixture['steps']
with sqlite3.connect(':memory:') as ledger:
    ledger.executescript('''
        CREATE TABLE device (id TEXT PRIMARY KEY, capacity INTEGER NOT NULL);
        CREATE TABLE owner (id TEXT PRIMARY KEY, device TEXT NOT NULL, bytes INTEGER NOT NULL, state TEXT NOT NULL);
    ''')
    for operation, context, owner, amount, wanted_status, wanted_bytes in steps:
        key = fixture['sessions'][context]
        total = 'SELECT COALESCE(SUM(bytes), 0) FROM owner WHERE device = ?'
        status = 'ok'
        if operation == 'configure':
            ledger.execute('INSERT OR IGNORE INTO device VALUES (?, ?)', (key, amount))
            capacity, = ledger.execute('SELECT capacity FROM device WHERE id = ?', (key,)).fetchone()
            status = 'ok' if capacity == amount else 'error'
        elif operation == 'reserve':
            limit = ledger.execute('SELECT capacity FROM device WHERE id = ?', (key,)).fetchone()
            if limit is None or amount <= 0 or amount > limit[0]:
                status = 'error'
            else:
                changed = ledger.execute('''
                    INSERT INTO owner
                    SELECT ?, ?, ?, 'reserved'
                    WHERE ? <= (SELECT capacity FROM device WHERE id = ?) -
                        (SELECT COALESCE(SUM(bytes), 0) FROM owner WHERE device = ?)
                ''', (owner, key, amount, amount, key, key)).rowcount
                status = 'ready' if changed == 1 else 'pending'
        elif operation in ('commit', 'retire'):
            previous, following = ('reserved','live') if operation == 'commit' else ('live','retiring')
            assert ledger.execute('UPDATE owner SET state = ? WHERE id = ? AND device = ? AND state = ?',
                                  (following, owner, key, previous)).rowcount == 1
        elif operation == 'cancel':
            assert ledger.execute("DELETE FROM owner WHERE id = ? AND device = ? AND state = 'reserved'",
                                  (owner, key)).rowcount == 1
        else:
            assert operation == 'complete'
            ledger.execute("DELETE FROM owner WHERE device = ? AND state = 'retiring'", (key,))
        observed, = ledger.execute(total, (key,)).fetchone()
        assert (status, observed) == (wanted_status, wanted_bytes), (operation, context, owner, status, observed)
    assert ledger.execute('SELECT COUNT(*) FROM owner').fetchone() == (0,)
print(f"{len(steps)} attachment memory steps matched SQLite {sqlite3.sqlite_version}", flush=True)
fixture_rust = ',\n'.join('(' + ', '.join(json.dumps(value) for value in row) + ')' for row in steps)
source += '\nconst ATTACHMENT_MEMORY_STEPS: &[(&str, &str, &str, u64, &str, u64)] = &[\n' + fixture_rust + '\n];\n'
source += '\n' + (ticket / 'check-wgpu-attachment-memory-dec13.rs').read_text()
binary = out / ('w.exe' if sys.platform == 'win32' else 'w')
subprocess.run(['repo', 'tools', 'exec', '--light', 'rustc', '--',
                '--edition=2024', '--test', '-', '-o', str(binary)], input=source, text=True, check=True)
subprocess.run([str(binary), '--nocapture'], check=True)
print('extracted admission and retirement SHA-256', hashlib.sha256(source.encode()).hexdigest())
