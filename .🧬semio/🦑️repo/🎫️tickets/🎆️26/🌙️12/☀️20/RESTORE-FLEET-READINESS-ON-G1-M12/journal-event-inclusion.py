"""📍 Recheck one exact signed-window journal line using anchored descriptors."""
import hashlib
import json
import os
from pathlib import Path
import runpy
import stat
import sys
import time

ticket=Path(__file__).parent
scanner=runpy.run_path(str(ticket/'checkpoint-head-extents.py'))
base=scanner['base']; raw=sys.stdin.buffer.read(384*1024+1)
if len(raw)>384*1024: raise ValueError('input bound')
data=json.loads(raw,object_pairs_hook=base.unique)
if set(data)!={'document','origin','segment','offset','lineSha256','line'}: raise ValueError('input shape')
document=data['document']; origin=data['origin']; segment=data['segment']; offset=data['offset']; digest=data['lineSha256']; line=data['line']
base.integer(segment,0,999999999999); base.integer(offset,0,base.LIMIT); base.digest(digest)
if type(origin) is not str or base.ORIGIN.fullmatch(origin) is None or type(line) is not str: raise ValueError('index')
expected=line.encode('utf-8','strict')
if not 1<=len(expected)<=65536 or not expected.endswith(b'\n') or expected.count(b'\n')!=1 or hashlib.sha256(expected).hexdigest()!=digest: raise ValueError('line')
row=json.loads(expected,object_pairs_hook=base.unique)
if type(row) is not dict or type(row.get('hlc')) is not str or not row['hlc'].endswith('-'+origin): raise ValueError('origin')
head=document['heads'][origin]; window=document['catchup']['origins'][origin]; start=window['start']
if head.get('kind')!='head' or not start['segment']<=segment<=head['segment'] or (segment==start['segment'] and offset<start['bytes']): raise ValueError('outside catch-up')
if segment==head['segment']: size=head['bytes']; target=head['segmentSha256']
else:
    matches=[x for x in window['earlier'] if x['segment']==segment]
    if len(matches)!=1: raise ValueError('unsigned segment')
    size=matches[0]['bytes']; target=matches[0]['sha256']
if offset+len(expected)>size: raise ValueError('past signed extent')
root=Path(sys.argv[1]); named=root.lstat()
if not stat.S_ISDIR(named.st_mode): raise ValueError('physical root')
fd=os.open(root,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW); dirs=[]; filefd=None
try:
    before=base.ident(os.fstat(fd))
    if before!=base.ident(named): raise ValueError('root changed')
    deadline=time.monotonic()+20
    scanner['verify'](fd,document,list(document['heads']),deadline)
    parent=fd
    for name in ('v1','origins',origin,'segments'):
        item=os.open(name,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW,dir_fd=parent)
        dirs.append((item,parent,name,base.ident(os.fstat(item)))); parent=item
    name=f'{segment:012}.jsonl'; filefd=os.open(name,os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK,dir_fd=parent)
    info=os.fstat(filefd); identity=base.ident(info)
    if not stat.S_ISREG(info.st_mode) or info.st_size!=size: raise ValueError('extent')
    h=hashlib.sha256(); remaining=size
    while remaining:
        if time.monotonic()>deadline: raise TimeoutError('deadline')
        chunk=os.read(filefd,min(65536,remaining))
        if not chunk: raise ValueError('short extent')
        remaining-=len(chunk); h.update(chunk)
    if h.hexdigest()!=target or (offset and os.pread(filefd,1,offset-1)!=b'\n') or os.pread(filefd,len(expected),offset)!=expected: raise ValueError('line or extent mismatch')
    if identity!=base.ident(os.fstat(filefd)) or identity!=base.ident(os.stat(name,dir_fd=parent,follow_symlinks=False)): raise ValueError('segment changed')
    for child,owner,part,prior in dirs:
        if base.ident(os.fstat(child))!=prior or base.ident(os.stat(part,dir_fd=owner,follow_symlinks=False))!=prior: raise ValueError('directory changed')
    if before!=base.ident(os.fstat(fd)) or before!=base.ident(root.lstat()): raise ValueError('root changed')
    print(json.dumps({'included':True,'event':row},separators=(',',':')))
finally:
    if filefd is not None: os.close(filefd)
    for child,_,_,_ in reversed(dirs): os.close(child)
    os.close(fd)
