"""🧪 Independent phase/receipt law for nested Original Work scheduling."""
import json
from pathlib import Path
rows=json.loads(Path(__file__).with_name('native-nested-work-phases.json').read_text())
for row in rows:
 phase='local'; events=[]; action=None; work=0; binding=('scope-1','issuer-1','source-1'); pending=None
 if not row['localGrant']:
  events.append('local_refused')
  assert (phase,action,pending,work)==('local',None,None,0)
 else:
  action=('local',binding);work+=1;events.append('local_paid');action=None;phase='native'
  assert action is None
  action=('native',binding)
  if row['nativePending']:
   pending=action;events.append('native_pending');assert pending[1]==binding
   assert pending[1]!=('scope-2','issuer-1','source-1')
   assert pending[1]!=('scope-1','issuer-2','source-1')
   assert pending[1]!=('scope-1','issuer-1','source-2')
   action=pending
  assert action[1]==binding;work+=1;events.append('native_settled');action=None;pending=None;phase='done'
  assert (work,phase)==(2,'done')
 assert events==row['expected'],row['name']
print(f'{len(rows)} split phase, custody and single-count Work cases passed')
