import json
import pathlib
import sqlite3

fixture = json.loads(pathlib.Path(__file__).with_name('bim-inline-cells.vectors.json').read_text())
db = sqlite3.connect(':memory:')
for case in fixture['cases']:
    text = case.get('printed')
    if text is None:
        text = case.get('printedPrefix', '') + case['printedUnit'] * case['repeat']
    db.execute('create temp table words (position integer, length integer)')
    db.executemany('insert into words values (?, ?)', enumerate(map(len, text.split())))
    lines = db.execute('''with recursive wrapped(i, used, lines) as (
        values(0, 0, 1)
        union all
        select i + 1,
            case when used > 0 and used + 1 + length <= :capacity then used + 1 + length
                 else length - ((length - 1) / :capacity) * :capacity end,
            lines + case when used > 0 and used + 1 + length <= :capacity then 0
                         else (used > 0) + ((length - 1) / :capacity) end
        from wrapped join words on position = i
    ) select lines from wrapped order by i desc limit 1''', {'capacity': fixture['capacity']}).fetchone()[0]
    assert lines == case['lines'], (case, lines)
    db.execute('drop table words')
print(f"{len(fixture['cases'])} vector geometries matched SQLite")
