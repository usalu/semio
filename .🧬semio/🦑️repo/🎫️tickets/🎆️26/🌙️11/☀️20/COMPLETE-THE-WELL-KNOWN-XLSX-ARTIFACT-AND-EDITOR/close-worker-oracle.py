import json
import pathlib
import re
import sqlite3

root = pathlib.Path.cwd()
plugin = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin'
runtime = plugin / '⚛️reactor/🏃️runtime'
life = runtime / '📥️staging/♻️reactor-lifecycle'
source = (life / '🧹️cleanup-vocabulary/🦀️.rs').read_text()
fixture = json.loads((plugin / '🕹️interaction/📡️live/📨️dispatch/🧪️tests/📨️dispatch/close-worker.fixture.json').read_text())
classifier = re.search(r'pub fn close_worker_reason\(detail: &\[u8\]\) -> u8 \{\s*match detail \{(.*?)\n    \}\n\}', source, re.S).group(1)
labels = re.search(r"pub fn close_worker_reason_label\(reason: u8\) -> &'static str \{\s*match reason \{(.*?)\n    \}\n\}", source, re.S).group(1)
codes = re.findall(r'b"([^"]*)" => (\d+),', classifier)
names = re.findall(r'(\d+) => "([^"]*)",', labels)
assert re.sub(r'b"[^"]*" => \d+,|_ => 0,|\s+', '', classifier) == ''
assert re.sub(r'\d+ => "[^"]*",|_ => "worker detail withheld",|\s+', '', labels) == ''
db = sqlite3.connect(':memory:')
db.execute('create table codes (detail text primary key, code integer unique)')
db.execute('create table labels (code integer primary key, label text)')
db.executemany('insert into codes values (?, ?)', codes)
db.executemany('insert into labels values (?, ?)', names)
for row in fixture:
    code = db.execute('select coalesce((select code from codes where detail = ?), 0)', (row['detail'],)).fetchone()[0]
    label = db.execute("select coalesce((select label from labels where code = ?), 'worker detail withheld')", (code,)).fetchone()[0]
    assert (code, label) == (row['code'], row['label']), row
assert len(codes) == len(names) == len(fixture) - 1
registry = (life / '🗃️instance-registry/🦀️.rs').read_text()
pump = (life / '🧯️cleanup-pumps/🦀️.rs').read_text()
tests = (plugin / '🕹️interaction/📡️live/📨️dispatch/🧪️tests/📨️dispatch/🦀️.rs').read_text()
turns = (runtime / '📦️instances/🔁️cleanup-turns/🦀️.rs').read_text()
assert 'pub worker_reason: AtomicU8' in registry
for body in (pump, tests):
    assert re.search(r'RuntimeCloseWorkerState\s*\{[^}]*worker_reason:\s*AtomicU8::new\(0\)', body, re.S)
assert 'life_cleanup_vocabulary::close_worker_reason' in turns
assert 'state.worker_reason.store(reason, Ordering::SeqCst)' in turns
print(f'{len(fixture)} fixture cases passed SQLite oracle; both constructors and provider edges present')
