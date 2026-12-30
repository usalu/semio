from pathlib import Path
import json
import sqlite3
import sys

ticket, leaf = map(Path, sys.argv[1:])
cases = json.loads((ticket / 'iso-selection-target-law.json').read_text())['cases']
db = sqlite3.connect(':memory:')
db.execute('create table selection (position integer primary key, id text not null)')
for case in cases:
    db.execute('delete from selection')
    db.executemany('insert into selection values (?, ?)', enumerate(case['ids']))
    observed, = db.execute(
        "select :identity <> '' and exists (select 1 from selection where position = :position and id = :identity) and (select count(*) from selection where id = :identity) = 1",
        {'identity':case['expectedId'],'position':case['index']},
    ).fetchone()
    if bool(observed) != case['accepted']:
        raise AssertionError(case)

diff = (leaf / '🔺️diff/🦀️.rs').read_text()
inverse = (leaf / '↩️inverse/🦀️.rs').read_text()
assert 'pub(super) fn selected_constraint' in diff, 'The cold diff ignores the required selection identity'
assert 'payload.expected_id.is_empty()' in diff and 'row.id == payload.expected_id' in diff
assert 'selected_constraint(payload, base)' in diff and 'selected_constraint(payload, base)' in inverse
assert '.filter(|entry| entry.id == payload.expected_id)' in diff
assert 'Iso16757SelectionConstraintsStep::remove(payload.index, row.id.clone())' in diff
print(f'{len(cases)} neutral selection identity cases agree with SQLite, diff and inverse')
