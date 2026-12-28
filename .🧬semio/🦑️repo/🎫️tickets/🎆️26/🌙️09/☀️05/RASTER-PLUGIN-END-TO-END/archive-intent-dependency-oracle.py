import json
import sqlite3
import sys
import tomllib
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = json.loads(Path(__file__).with_name('archive-intent-dependency.fixture.json').read_text())
manifest = root / fixture['manifest']
with manifest.open('rb') as file:
    consumer = tomllib.load(file)
with (root / fixture['dependencyManifest']).open('rb') as file:
    dependency = tomllib.load(file)
with (root / 'Cargo.lock').open('rb') as file:
    lock = tomllib.load(file)
db = sqlite3.connect(':memory:')
db.execute('create table edge (consumer text, dependency text)')
db.executemany('insert into edge values (?, ?)', [(package['name'], edge.split(' ')[0]) for package in lock['package'] for edge in package.get('dependencies', [])])
assert 'pub use semio_plugin_document_media::ArchiveLoadIntent;' in (root / fixture['facade']).read_text()
assert 'semio_plugin_instance_docs::ArchiveLoadIntent::Restore' in (root / fixture['callsite']).read_text()
assert consumer['package']['name'] == fixture['consumer']
assert dependency['package']['name'] == fixture['dependency']
assert (manifest.parent / consumer['dependencies'][fixture['dependency']]['path']).resolve() == (root / fixture['dependencyManifest']).parent.resolve()
assert db.execute('select count(*) from edge where consumer = ? and dependency = ?', (fixture['consumer'], fixture['dependency'])).fetchone()[0] == 1
print('archive intent dependency: manifest and lock agree')
