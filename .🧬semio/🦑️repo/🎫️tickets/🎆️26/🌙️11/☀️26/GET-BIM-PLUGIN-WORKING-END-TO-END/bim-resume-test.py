import importlib.util
import json
from pathlib import Path
import sqlite3
p=Path(__file__).parent
spec=importlib.util.spec_from_file_location('resume',p/'bim-resume-plan.py')
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
db=sqlite3.connect(':memory:')
for row in json.loads((p/'bim-resume-vectors.json').read_text()):
    actual=m.classify(row['state'],row['failure'],row['log'],row['files'])
    oracle=db.execute("select case when ?='running' then 'pending' when not ? then 'other' when ? not in ('failed','finished') or ?<>0 or instr(?, '[capacity] admitted command')>0 or instr(?, 'Browser launched')>0 then 'failure' when instr(?, '[capacity] waiting ')=0 or instr(?, 'Capacity execution failed')=0 or instr(?, 'command needs at least ') = 0 or instr(?, 'current effective limit')=0 or instr(?, 'stayed below the request for 180 s')=0 then 'failure' else 'retry' end",(row['state'],row['failure'],row['state'],row['files'],row['log'],row['log'],row['log'],row['log'],row['log'],row['log'],row['log'])).fetchone()[0]
    assert actual==oracle==row['expected'],row['name']
actual=(m.FOLDER/'house-gbxml.log').read_text()
assert m.classify('failed',True,actual,0)=='retry'
assert m.plan()['state']=='pending'
print('seven neutral vectors agree with SQLite; real failed phase classifies as pre-admission; active owner remains pending')

import io
import sys
import tempfile
from unittest.mock import patch
from types import SimpleNamespace
with tempfile.TemporaryDirectory(dir=p/'🗑️generated') as directory:
    root=Path(directory);(root/'🗑️generated').mkdir(); outcomes=[1,0]; calls=[]
    class Child:
        def __init__(self,args,**kwargs):
            name=args[args.index('--house-isolated')+1];calls.append(name)
            phase={'gbxml':'house-gbxml','ifc':'house-ifc'}[name]
            folder=root/'🗑️generated'/f'acceptance-123-{len(calls):08x}';folder.mkdir()
            self.log=folder/(phase+'.log');self.log.write_text('[capacity] admitted command\n')
            self.stdout=io.StringIO('Starting '+str(self.log)+'\n');self.code=outcomes.pop(0)
        def __enter__(self):return self
        def __exit__(self,*args):return False
        def wait(self):return self.code
    result={'state':'terminal','retry':['house-gbxml','house-ifc'],'failures':[]}
    pending={'state':'pending','retry':[],'failures':[]}
    states=iter([pending,result,result,result])
    state=lambda:next(states,result)
    cap=json.dumps({'host':{'pressure':'normal'},'evaluation':{'headroomMegabytes':4000,'reachableMegabytes':4000}}).encode()
    with patch.object(m,'TICKET',root),patch.object(m,'plan',side_effect=state),patch.object(m,'require_hold'),patch.object(m.os,'kill'),patch.object(m.time,'sleep'),patch.object(m.subprocess,'check_output',return_value=cap),patch.object(m.subprocess,'Popen',side_effect=Child),patch.object(sys,'argv',['resume','--watch']):
        try:m.main();raise AssertionError('failed replay was lost')
        except RuntimeError as error:assert 'Unresolved acceptance failures' in str(error) and 'admitted' in str(error)
    assert calls==['gbxml','ifc'] and not (root/'🗑️generated'/'bim-resume-5f47.owner').exists()
print('synthetic watch continues after admitted failure and preserves nonzero outcome')
with patch.object(m,'plan',return_value={'state':'success','retry':[],'failures':[]}),patch.object(m.subprocess,'Popen',side_effect=AssertionError('unexpected suite')),patch.object(sys,'argv',['resume','--watch']):m.main()
print('terminal success launches no suite')
