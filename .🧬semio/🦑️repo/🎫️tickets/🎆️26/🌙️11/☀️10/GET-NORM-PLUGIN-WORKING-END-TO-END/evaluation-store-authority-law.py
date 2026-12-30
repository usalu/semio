from pathlib import Path
import json
import sqlite3
import sys

owner = Path(sys.argv[1])
case = json.loads((owner / '🧪️tests/store-read.json').read_text())
assert case['businessOperation'] != case['callerOperation']
assert case['generation'] != case['callerGeneration']
db = sqlite3.connect(':memory:')
evaluate = '''
SELECT :same_caller AND :same_root
       AND :document_generation = :captured_generation
       AND :document_revision = :captured_revision
'''
known = {
    'same_caller': 1,
    'same_root': 1,
    'document_generation': case['generation'],
    'captured_generation': case['generation'],
    'document_revision': case['revisionByte'],
    'captured_revision': case['revisionByte'],
}
scenarios = [
    ({}, 1),
    ({'same_caller': 0}, int(not case['foreignCallerRefused'])),
    ({'same_root': 0}, int(not case['wrongSnapshotRefused'])),
    ({'captured_generation': case['generation'] + 1}, int(not case['supersededReadRefused'])),
    ({'captured_revision': case['revisionByte'] + 1}, 0),
]
for override, expected in scenarios:
    assert db.execute(evaluate, known | override).fetchone() == (expected,)

source = (owner / '🦀️.rs').read_text()
advance = source.split('    pub fn advance(', 1)[1].split('    pub fn source(', 1)[0]
assert 'source.matches(cx)' in advance
assert 'read.commit_authority_matches(generation, revision)' in advance
assert 'std::ptr::eq(root, snapshot)' in advance
assert 'input.validate_current(snapshot, cx)?' in advance
assert 'operation.generation != cx.generation()' not in advance
assert 'operation.operation_id != cx.operation()' not in advance
print('Five Store read cases agree with SQLite and the physical/committed authority checks')
