import hashlib, json, sqlite3
from pathlib import Path
f=json.loads(Path('🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧪️tests/copy-version.json').read_text())
old,new,other=(bytes(f[k]) for k in ('old','new','other'))
hashof=lambda b:hashlib.sha256(b).hexdigest()
db=sqlite3.connect(':memory:')
db.executescript('CREATE TABLE checkpoint(id TEXT, revision INTEGER, digest TEXT, data BLOB); CREATE TABLE mark(id TEXT, revision INTEGER, digest TEXT); CREATE TABLE held(id TEXT, hash TEXT); CREATE TABLE copied(id TEXT, data BLOB, hash TEXT);')
db.executemany('INSERT INTO checkpoint VALUES(?,?,?,?)',[('source',1,hashof(old),old),('source',2,hashof(new),new)])
db.execute('INSERT INTO mark VALUES(?,?,?)',('source',1,hashof(old)));db.execute('INSERT INTO held VALUES(?,?)',('copy','h1'))
def publish(candidate):
    row=db.execute('SELECT c.data FROM checkpoint c JOIN mark m ON m.id=c.id AND m.revision=c.revision AND m.digest=c.digest WHERE c.id=? AND c.digest=?',('source',hashof(candidate))).fetchone()
    if row is None or row[0] != candidate: return False
    db.execute('INSERT INTO copied VALUES(?,?,?)',('copy',candidate,db.execute('SELECT hash FROM held WHERE id=?',('copy',)).fetchone()[0]));return True
assert not publish(other)
assert publish(old)
assert db.execute('SELECT data,hash FROM copied').fetchone()==(old,'h1')
assert db.execute('SELECT data FROM checkpoint WHERE revision=2').fetchone()[0]==new
print('SQLite/hashlib exact marked checkpoint and held-reference oracle passed')
