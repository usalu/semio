"""🧪 Independently model retained preimages across synthetic stage faults."""
import json
from pathlib import Path

rows=json.loads(Path(__file__).with_name('native-stage-custody-cases.json').read_text())
phases=('backup','after-digest','after-gate','after-target','before-commit')
assert len(rows)==9 and len({row['name'] for row in rows})==len(rows)
for row in rows:
    old={'target':'old-target','digest':'old-digest','gate':'old-gate'}
    new={'target':'new-target','digest':'new-digest','gate':'new-gate'}
    files=old.copy(); custody=old.copy(); pending=True
    faults=set(row['faults']); fault=None
    for phase in phases:
        if phase=='after-digest': files['digest']=new['digest']
        if phase=='after-gate': files['gate']=new['gate']
        if phase=='after-target': files['target']=new['target']
        if row['foreign']=='target' and phase=='after-target': files['target']='foreign-target'
        if row['foreign']=='gate' and phase=='after-gate': files['gate']='foreign-gate'
        if phase in faults or 'crash:'+phase in faults: fault=phase; break
    assert fault is not None
    if 'crash:'+fault not in faults and 'rollback' not in faults:
        for key in ('target','digest','gate'):
            if files[key]==old[key]: continue
            if files[key]!=new[key]: break
            files[key]=old[key]
        else: pending=False
    outcome='held' if pending else 'restored'
    assert outcome==row['expected'],row['name']
    assert custody==old,row['name']
    if outcome=='restored': assert files==old,row['name']
    if row['foreign']!='none': assert files[row['foreign']]=='foreign-'+row['foreign'],row['name']
print(json.dumps({'cases':len(rows),'model':'independent synthetic state only','passed':True}))
