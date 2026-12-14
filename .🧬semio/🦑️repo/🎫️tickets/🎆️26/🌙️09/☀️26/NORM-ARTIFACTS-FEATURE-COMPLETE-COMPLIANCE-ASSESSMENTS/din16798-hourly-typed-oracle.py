import json, sqlite3, sys

with open(sys.argv[1], encoding='utf-8') as file:
    law = json.load(file)
db = sqlite3.connect(':memory:')
evidence = dict(law['evidence'], samples=[law['sample']] * law['sampleCount'])
result = db.execute("select json_array_length(?, '$.samples'), count(*), min(json_extract(value, '$.outdoorMeanC')), max(json_extract(value, '$.operativeC')), min(json_extract(value, '$.occupiedFraction')) from json_each(?, '$.samples')", (json.dumps(evidence), json.dumps(evidence))).fetchone()
assert result == (8760, 8760, law['sample']['outdoorMeanC'], law['sample']['operativeC'], law['sample']['occupiedFraction']), result
print('SQLite JSON1 verified 8760 fixture samples')
