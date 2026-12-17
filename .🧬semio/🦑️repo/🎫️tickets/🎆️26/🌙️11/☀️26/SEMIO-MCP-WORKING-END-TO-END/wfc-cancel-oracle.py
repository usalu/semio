import importlib.util, json, sqlite3
from pathlib import Path
here = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('wfc_cancel_probe', here / 'wfc-cancel-probe.py')
probe = importlib.util.module_from_spec(spec); spec.loader.exec_module(probe)
cases = json.loads((here / 'wfc-cancel-cases.json').read_text())
db = sqlite3.connect(':memory:')
db.execute('create table events(kind text, ordinal integer)')
for row in cases:
    db.execute('delete from events')
    db.executemany('insert into events values (?,?)', row['events'])
    request = db.execute("select min(ordinal) from events where kind='cancel-requested'").fetchone()[0]
    finish = db.execute("select max(ordinal) from events where kind='cancelled'").fetchone()[0]
    sql = row['state']=='cancelled' and row['proposalState']=='none' and request is not None and finish is not None and row['progress'] < request < finish
    page = {'state':row['state'],'proposalState':row['proposalState'],'events':[{'kind':kind,'ordinal':ordinal} for kind,ordinal in row['events']]}
    assert bool(sql) == row['accepted'] == probe.cancelled_running_attempt(page, row['progress']), row['id']
print(f'SQLite: {len(cases)} cancellation settlement cases passed')
