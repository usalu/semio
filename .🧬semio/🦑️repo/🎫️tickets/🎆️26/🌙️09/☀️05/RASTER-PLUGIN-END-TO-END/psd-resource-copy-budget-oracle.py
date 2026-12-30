from pathlib import Path
import sqlite3

path = Path(__file__).with_name('resource-copy-budget.txt')
db = sqlite3.connect(':memory:')
db.execute('create table budgets (n integer primary key, bytes integer)')
for line in path.read_text().splitlines():
    name, length, budgets, cancel, expected, terminal = line.split('|')
    length = int(length); cancel_turn = int(cancel) if cancel != '-' else 2**31 - 1
    db.execute('delete from budgets')
    db.executemany('insert into budgets values (?,?)', enumerate(map(int, budgets.split(',')), 1))
    rows = db.execute('''with recursive walk(n,copied) as (
      select 0,0 union all select walk.n+1,min(?,copied+budgets.bytes)
      from walk join budgets on budgets.n=walk.n+1
      where walk.n < ? and (walk.n=0 or copied < ?)
    ) select n,copied from walk where n>0 order by n''', (length, cancel_turn, length)).fetchall()
    assert ','.join(str(row[1]) for row in rows) == expected, name
    status = 'cancelled' if rows and rows[-1][0] == cancel_turn else 'complete' if rows and rows[-1][1] == length else 'pending'
    assert status == terminal, (name,status,terminal)
print('6 resource copy budget cases matched SQLite')
