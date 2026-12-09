import json, sqlite3, sys
cases=json.load(sys.stdin)['cases']
db=sqlite3.connect(':memory:')
for row in cases:
    stored, signal = db.execute("select ? = 'ok', 1", (row['write'],)).fetchone()
    print(json.dumps({'name':row['name'],'persisted':bool(stored),'signalAttempted':bool(signal),'phase':'intent'}))
