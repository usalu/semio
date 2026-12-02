"""🕰️ Check the presence clock custody contract and independently replay its transitions in SQLite."""
from pathlib import Path
import json
import sqlite3

ticket = Path(__file__).resolve().parent
reactor = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor')
turn = (reactor / '🔄️turn/⌨️command-ingress-turn/🦀️.rs').read_text()
ops = (reactor / '🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs').read_text()
readmit = turn.split('fn readmit_pending_presence', 1)[1].split('async fn exchange_presence', 1)[0]
admit = turn.split('async fn admit_presence_page', 1)[1].split('async fn admit_first_generic_page', 1)[0]
first = ops.split('pub fn plugin_admit_presence_page<', 1)[1].split('pub fn plugin_push_reserved_presence_page<', 1)[0]
assert 'ReservedPresence' not in turn
assert '.await' not in readmit
assert admit.count('.await') == 1
assert admit.index('.await') < admit.index('plugin_admit_presence_page(')
assert first.count('try_borrow_mut()') == 1
assert first.count('find_instance(') == 1
assert '.await' not in first
assert first.index('reserve_presence_ingress(') < first.index('incoming.take()')

with sqlite3.connect(':memory:') as db:
    db.execute('create table custody (id text primary key, owner text, clock_ready integer)')
    actions = {
        'wait': 'update custody set clock_ready=0',
        'cancel': 'update custody set clock_ready=0',
        'ready': 'update custody set clock_ready=1',
        'refuse': 'update custody set clock_ready=0 where clock_ready=1',
        'accept': "update custody set owner='instance', clock_ready=0 where clock_ready=1",
    }
    cases = json.loads((ticket / 'presence-clock-custody.json').read_text())['cases']
    for case in cases:
        db.execute('delete from custody')
        db.execute('insert into custody values (?, ?, 0)', (case['page'], case['initial']))
        for operation, owner in case['steps']:
            db.execute(actions[operation])
            assert db.execute('select id, owner from custody').fetchall() == [(case['page'], owner)]
    print(f'{len(cases)} presence custody traces passed; mounted admission preserves ownership before and after the clock')
