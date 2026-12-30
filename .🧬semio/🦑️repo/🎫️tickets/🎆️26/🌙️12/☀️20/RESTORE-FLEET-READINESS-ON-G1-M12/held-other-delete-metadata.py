"""📏 Bound eligible paths by metadata without opening candidate contents."""
from collections import Counter
import json
import os
from pathlib import Path
import runpy
import stat
import time

ticket = Path(__file__).parent
worker = runpy.run_path(str(ticket/'held-other-delete-custody.py'))
reader = runpy.run_path(str(ticket/'working-preimage.py'))
custody = runpy.run_path(str(ticket/'queue-overlap-working-custody.py'))
profile = json.loads(worker['input_bytes'](worker['OBS']/'other-delete-profile-1022.json',worker['PROFILE_SHA'],1024*1024))
protected = {x.casefold() for x in json.loads(worker['input_bytes'](worker['PROTECTED'],worker['PROTECTED_SHA'],1024*1024))}
assert len(profile['rows'])==427 and len(protected)==906
root = os.open(ticket.parents[6],os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
counts=Counter(); size=0; deadline=time.monotonic()+10
try:
    for row in profile['rows']:
        if row['status']!='candidate': continue
        path=row['path']; parts=path.split('/')
        if parts[0] not in worker['ALLOWED_ROOTS'] or not reader['safe_path'](path) or any(p.startswith('._') for p in parts) or worker['protected'](path,protected): counts['excluded-recheck']+=1; continue
        if time.monotonic()>deadline: counts['deadline']+=1; continue
        try:
            dirs,parent,leaf=custody['parent_of'](root,path)
            try:
                if any(os.fstat(fd).st_dev!=os.fstat(root).st_dev for fd,_,_ in dirs) or not custody['stable_dirs'](dirs): raise ValueError('parent')
                try: info=os.stat(leaf,dir_fd=parent,follow_symlinks=False)
                except FileNotFoundError: counts['absent']+=1; continue
                if not custody['stable_dirs'](dirs): raise ValueError('parent changed')
                if stat.S_ISREG(info.st_mode): counts['regular']+=1; size+=info.st_size
                elif stat.S_ISLNK(info.st_mode): counts['link']+=1
                else: counts['other']+=1
            finally:
                for fd,_,_ in reversed(dirs): os.close(fd)
        except (OSError,ValueError): counts['uncertain']+=1
finally: os.close(root)
print(json.dumps({'counts':dict(counts),'regularBytes':size,'candidateCount':sum(counts.values()),'onlyMetadata':True}))
