"""🛡️ Says what an undeclared entry comes to by what it holds, using SQLite."""
import json
import sqlite3
import sys

db = sqlite3.connect(':memory:')
db.execute('CREATE TABLE cases (name TEXT, role TEXT)')
db.executemany('INSERT INTO cases VALUES (?,?)', json.loads(sys.argv[1]).items())
print(json.dumps(dict(db.execute("SELECT name, CASE role WHEN 'empty' THEN 'removed' ELSE 'kept' END FROM cases"))))
