"""🧪 Compare one scratch preimage with an authenticated-row diagnostic input."""
import json
import os
from pathlib import Path
import runpy
import sys
import time

ticket=Path(__file__).parent
raw=sys.stdin.buffer.read(65537)
if len(raw)>65536: raise ValueError('input bound')
value=json.loads(raw)
if set(value)!={'root','path','event','winner','expectedPreimage','cut','owner'}: raise ValueError('input fields')
generated=(ticket/'🗑️generated').resolve(strict=True)
root=Path(value['root']).resolve(strict=True)
if root==generated or generated not in root.parents: raise ValueError('scratch root required')
reader=runpy.run_path(str(ticket/'working-preimage.py'))
admission=runpy.run_path(str(ticket/'receive-admission.py'))
fd=os.open(root,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
try: working=reader['read'](fd,value['path'],time.monotonic()+5,max_bytes=1024*1024)
finally: os.close(fd)
request={'path':value['path'],'event':value['event'],'winner':value['winner'],'working':working,'expectedPreimage':value['expectedPreimage'],
 'observedCut':value['cut'],'expectedCut':value['cut'],'observedOwner':value['owner'],'expectedOwner':value['owner'],
 'holdIntent':'active','pathPolicy':'shared','observedPermissions':{'stage':True,'replace':True},'expectedPermissions':{'stage':True,'replace':True}}
result=admission['decide'](request,[],0)
print(json.dumps(result,separators=(',',':')))
