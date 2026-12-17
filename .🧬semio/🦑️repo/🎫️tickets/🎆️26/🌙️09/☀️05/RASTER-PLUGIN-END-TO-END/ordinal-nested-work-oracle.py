import json
import pathlib
import sqlite3

here = pathlib.Path(__file__).parent
source = pathlib.Path('🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🫴️receiving/🦀️.rs').read_text()
assert 'OwnedAdvanceSelection::Nested{work}' in source
assert 'binding.advance_nested(&mut self.generic.value,native,witness,body,work,grant_child(grant))' in source
db = sqlite3.connect(':memory:')
db.execute('create table cases(work integer, credit integer, admitted integer)')
fixture = pathlib.Path('🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🫴️receiving/🧪️tests/🧫️fixtures/🪜️nested-work.json')
for case in json.loads(fixture.read_text()):
    db.execute('insert into cases values(?,?,?)', (case['work'], case['credit'], case['admitted']))
assert db.execute('select count(*) from cases where admitted != (credit >= work)').fetchone()[0] == 0
print('ordinal nested work threshold law passed')
