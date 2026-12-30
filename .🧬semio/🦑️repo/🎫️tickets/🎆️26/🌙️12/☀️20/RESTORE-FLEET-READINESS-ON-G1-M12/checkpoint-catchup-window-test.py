"""🧪 Exercise cursor-to-head verification only on ticket-local synthetic files."""
import copy
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import sys
import tempfile

sys.dont_write_bytecode = True
here = Path(__file__).parent
spec = importlib.util.spec_from_file_location('catchup_window',here/'checkpoint-catchup-window.py')
window = importlib.util.module_from_spec(spec); spec.loader.exec_module(window)
fixture = json.loads((here/'checkpoint-catchup-window-cases.json').read_text())
scratch = Path(tempfile.mkdtemp(prefix='catchup-',dir=here/'🗑️generated'))
class Cancelled(Exception): pass
for case in fixture['cases']:
    data = copy.deepcopy(fixture['baseline'])
    for edit in case['changes']:
        parts = edit['path'].split('/')[1:]; target = data
        for key in parts[:-1]: target = target[int(key)] if type(target) is list else target[key]
        key = parts[-1]; target[int(key) if type(target) is list else key] = edit['value']
    root = scratch/case['name']; root.mkdir()
    for number,text in data['contents'].items(): (root/number).write_bytes(text.encode())
    opened = []; seen = set(); calls = [0]
    def open_segment(number):
        if number in seen: raise AssertionError('duplicate read')
        seen.add(number); fd = os.open(root/str(number),os.O_RDONLY|os.O_NOFOLLOW); opened.append(fd)
        actual = os.fstat(fd).st_size
        return fd,10 if case.get('lieSize') and number == 3 else actual
    def tick():
        calls[0] += 1
        if case.get('cancel') and calls[0] == 3: raise Cancelled()
    try:
        try: allowed = window.verify(data['start'],data['head'],data['segments'],open_segment,tick)
        except (ValueError,OSError,Cancelled): allowed = False
        if allowed != case['valid']: raise AssertionError(case['name'])
        for fd in opened: os.fstat(fd)
    finally:
        for fd in opened: os.close(fd)

def fail_before_open(start,head,segments,reason):
    """🧱 Ensure resource bounds refuse without touching any descriptor."""
    def forbidden(_): raise AssertionError('opened before refusal')
    try: window.verify(start,head,segments,forbidden,lambda:None)
    except ValueError as error:
        if str(error) != reason: raise
    else: raise AssertionError(reason)

head = {'segment':8,'bytes':1,'events':1,'segmentSha256':'0'*64}
prior = [{'segment':i,'bytes':8*1024*1024,'sha256':'0'*64} for i in range(8)]
fail_before_open({'segment':0,'bytes':0},head,prior,'aggregate segment limit')
fail_before_open({'segment':0,'bytes':0},{**head,'segment':129},[],'window range')
long_file = scratch/'oversized-line'; raw = b'x'*65536+b'\n'; long_file.write_bytes(raw); fd = os.open(long_file,os.O_RDONLY|os.O_NOFOLLOW)
try:
    try: window.verify({'segment':0,'bytes':0},{'segment':0,'bytes':len(raw),'events':1,'segmentSha256':hashlib.sha256(raw).hexdigest()},[],lambda _:(fd,len(raw)),lambda:None)
    except ValueError as error:
        if str(error) != 'line limit': raise
    else: raise AssertionError('line limit')
    os.fstat(fd)
finally: os.close(fd)
print(json.dumps({'cases':len(fixture['cases']),'extraBounds':3,'scratch':str(scratch),'test':'synthetic-only','receipt':False}))
