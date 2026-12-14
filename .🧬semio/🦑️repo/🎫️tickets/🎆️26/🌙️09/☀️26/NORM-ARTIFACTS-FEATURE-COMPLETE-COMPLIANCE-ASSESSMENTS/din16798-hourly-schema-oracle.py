import json, sqlite3, sys

with open(sys.argv[1], encoding='utf-8') as file:
    law = json.load(file)
db = sqlite3.connect(':memory:')
query = """
select count(*) = 3
   and count(distinct key) = 3
   and sum(case when key in ('outdoorMeanC','operativeC','occupiedFraction')
                     and type in ('integer','real') then 1 else 0 end) = 3
   and coalesce(max(case when key = 'occupiedFraction' then value end) between 0 and 1, 0)
from json_each(?)
"""
for case in law['sampleCases']:
    result = bool(db.execute(query, (json.dumps(case['value']),)).fetchone()[0])
    assert result == case['valid'], (case['name'], result, case['valid'])
assert law['sampleBatchMax'] == 64 and law['sampleWorkUnits'] == 3
print(f"SQLite JSON1 verified {len(law['sampleCases'])} schema cases")
