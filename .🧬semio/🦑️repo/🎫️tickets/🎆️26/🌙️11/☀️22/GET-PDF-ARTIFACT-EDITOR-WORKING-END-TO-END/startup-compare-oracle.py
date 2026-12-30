import json, pathlib, sqlite3, urllib.parse

data = json.loads(pathlib.Path(__file__).with_name('startup-compare-vectors.json').read_text())
con = sqlite3.connect(':memory:')
con.execute('create table routes(stage text, path text, method text, target text, done text, status integer, cached integer)')
expected = {data['proof']['directory'] + '/' + name for name in data['proof']['files']}
for case in data['cases']:
    con.execute('delete from routes')
    e = case['journey'][0]['evidence']
    okay = case['journey'][0]['pass'] and not e['faults'] and 0 <= e['bootMs'] <= e['openedMs']
    for stage in ('boot', 'opened'):
        s = e[stage]
        okay = okay and s['dropped'] == 0 and not s['errors'] and s['workerLanes'] > 0 and s['totals']['wireBytes'] > 0 and s['totals']['workerWireBytes'] > 0 and s['totals']['failed'] == 0 and s['totals']['errorResponses'] == 0
        con.executemany('insert into routes values(?,?,?,?,?,?,?)', [(stage, urllib.parse.unquote(r['path']), r['method'], r['target'], r['done'], r['status'], r['cached']) for r in s['routes']])
        for path in expected:
            count, bad = con.execute("select count(*), coalesce(sum(method != 'GET' or target != 'worker' or done != 'complete' or status != 200 or cached != 0),0) from routes where stage=? and path=?", (stage,path)).fetchone()
            okay = okay and count > 0 and bad == 0
    assert bool(okay) == case['valid'], case['id']
print('independent sqlite vectors:', len(data['cases']))
