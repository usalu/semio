from pathlib import Path
import json
import sqlite3

cases = json.loads(Path(__file__).with_name('bim-agent-view-equality.vectors.json').read_text())
db = sqlite3.connect(':memory:')
db.execute('create table windows (side integer, i integer, id text, kind text)')
for case in cases:
    db.execute('delete from windows')
    n = case['windows']
    left = [(f'window-{i}', 'plan' if i%2 else 'sheet') for i in range(n)]
    right = list(left)
    if case['mutateAt'] is not None and case['substituteAt'] is None:
        i = case['mutateAt']
        right[i] = ('different', right[i][1])
    db.executemany('insert into windows values (?,?,?,?)', ((side,i,*row) for side,values in enumerate((left,right)) for i,row in enumerate(values)))
    sqlite_equal = not db.execute('select exists(select 1 from windows a join windows b on a.i=b.i where a.side=0 and b.side=1 and (a.id<>b.id or a.kind<>b.kind))').fetchone()[0]
    pos=0
    outcome=None
    turn=0
    original_wire='original-1'
    held_candidate=tuple(right)
    while outcome is None:
        if case['cancelAt'] == turn:
            outcome='cancelled'
            break
        wire='substitute-2' if case['substituteAt'] == turn else original_wire
        fresh=list(right)
        if wire != original_wire and case['mutateAt'] is not None:
            i=case['mutateAt']
            fresh[i]=('substitute',fresh[i][1])
        if wire == original_wire:
            assert tuple(fresh) == held_candidate
        if wire != original_wire:
            outcome='refused'
            break
        end=min(pos+case['page'],n)
        assert end-pos <= case['page']
        if left[pos:end] != list(held_candidate[pos:end]):
            outcome='different'
            break
        pos=end
        if pos == n:
            outcome='equal'
        turn += 1
    assert outcome == case['result'], case['name']
    if outcome in ('equal','different'):
        assert (outcome == 'equal') == sqlite_equal, case['name']
print(f'checked {len(cases)} large-roster source-custody model cases against SQLite')
