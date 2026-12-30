from pathlib import Path
import sqlite3

fixture = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/strict-topology.txt')
db = sqlite3.connect(':memory:')
db.execute('create table records (ordinal integer primary key, section integer, conflict integer)')
query = '''with recursive walk(n, depth, event, bad) as (
 select 0, 0, null, 0
 union all
 select n+1,
   depth + case when section=3 then 1 when section in (1,2) then -1 else 0 end,
   case when conflict or section not in (0,1,2,3) or (section=3 and depth>=?) or (section in (1,2) and depth=0) then null
        when section=3 then 'B'||depth when section=0 then 'L'||depth
        else 'E'||(depth-1)||case section when 1 then 'o' else 'c' end end,
   conflict or section not in (0,1,2,3) or (section=3 and depth>=?) or (section in (1,2) and depth=0)
 from walk join records on ordinal=n where not bad and n<?
) select n,depth,event,bad from walk order by n'''
count = 0
for line in fixture.read_text().splitlines():
    name, version, records, maximum, cancel, composite, expected, terminal = line.split('|')
    db.execute('delete from records')
    items = [] if records == '-' else records.split(',')
    for i, item in enumerate(items):
        sections = [int(x) for x in item.split('+')]
        db.execute('insert into records values (?,?,?)', (i, sections[-1], int(len(set(sections)) > 1)))
    max_steps = 0 if composite == '1' else len(items) if cancel == '-' else min(len(items), int(cancel))
    rows = db.execute(query, (int(maximum), int(maximum), max_steps)).fetchall()
    events = [row[2] for row in rows if row[2] is not None]
    last = rows[-1]
    status = ('unavailable' if composite == '1' else 'error' if last[3] else
              'cancelled' if cancel != '-' and len(events) == int(cancel) else
              'error' if last[1] else 'complete')
    assert (','.join(events) or '-') == expected, name
    assert status == terminal, (name, status, terminal)
    assert version in ('1', '2')
    count += 1
print(f'{count} strict topology vectors matched SQLite recursive walk')
