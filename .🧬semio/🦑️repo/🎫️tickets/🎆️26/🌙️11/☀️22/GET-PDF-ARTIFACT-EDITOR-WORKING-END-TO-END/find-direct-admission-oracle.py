import sqlite3
cases = [
 ('same hypothetical token', 'A', 'A', 'W', 'W', 'T1', 'T1', 1),
 ('revision changed', 'A', 'B', 'W', 'W', 'T1', 'T1', 0),
 ('wrong window', 'A', 'A', 'W', 'X', 'T1', 'T1', 0),
 ('missing window', 'A', 'A', 'W', None, 'T1', 'T1', 0),
 ('missing worker transient', 'A', 'A', 'W', 'W', 'T1', None, 0),
 ('missing render transient', 'A', 'A', 'W', 'W', None, 'T1', 0),
 ('ABA with distinct authority', 'A', 'A', 'W', 'W', 'T1', 'T3', 0),
]
db=sqlite3.connect(':memory:')
db.execute('create table evidence(name text, rendered_base text, command_base text, rendered_window text, admitted_window text, rendered_token text, current_token text, expected integer)')
db.executemany('insert into evidence values (?,?,?,?,?,?,?,?)',cases)
rows=db.execute('select name, expected, coalesce(rendered_base=command_base and rendered_window=admitted_window and rendered_token=current_token, 0) from evidence').fetchall()
for name,expected,actual in rows: assert expected == actual,(name, expected, actual)
print(f'{len(rows)} independent SQLite owner and missing-authority cases passed')
