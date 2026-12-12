import json,sqlite3
from pathlib import Path
p=Path(__file__).parent
rows=json.loads((p/'selected-volume-vectors.json').read_text())
schema=json.loads((p/'selected-volume-vectors.schema.json').read_text())
assert set(schema['items']['required'])=={'name','compile','selected','cancelled','free','limit','expected'}
db=sqlite3.connect(':memory:')
for row in rows:
    assert set(row)==set(schema['items']['required']) and len(row['free'])==3
    v=row['free'];actual='skip' if not row['compile'] or not row['selected'] else 'cancel' if row['cancelled'] else 'unknown' if None in v else 'short' if min(v)<row['limit'] else 'admit'
    expected=db.execute('select case when not ? or not ? then "skip" when ? then "cancel" when ? is null or ? is null or ? is null then "unknown" when min(?,?,?) < ? then "short" else "admit" end',(row['compile'],row['selected'],row['cancelled'],*v,*v,row['limit'])).fetchone()[0]
    assert actual==expected==row['expected'],row['name']
patch=(p/'selected-volume-admission.patch').read_text()
assert patch.count('+        if let Err(code) = selected_volume()')==1
assert patch.count('+            if let Err(code) = selected_volume()')==1
assert 'selectedVolumeAdmissionBytes' in patch and '8589934592' in patch
print(f'{len(rows)} neutral vectors agree with SQLite; staged call placement verified, not compiled')
