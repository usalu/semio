"""🧪 Exercise the byte-prefix reader using synthetic ticket-local stores only."""
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import sys
import tempfile
import time

sys.dont_write_bytecode = True
here = Path(__file__).parent
spec = importlib.util.spec_from_file_location('cut_prefix',here/'cut-prefix.py')
prefix = importlib.util.module_from_spec(spec); spec.loader.exec_module(prefix)
fixture = json.loads((here/'cut-prefix-cases.json').read_text())
scratch = Path(tempfile.mkdtemp(prefix='cut-pfx-',dir=here/'🗑️generated'))
sha = lambda b: hashlib.sha256(b).hexdigest()
manifest_for_check = None
for case in fixture['cases']:
    root = scratch/case['name']; segment = root/'v1/origins/g1-m10/segments/000000000000.jsonl'; segment.parent.mkdir(parents=True)
    data = b'{"path":"synthetic-a"}\n{"path":"synthetic-b"}\n'
    head = {'version':1,'segment':0,'bytes':len(data),'events':2,'hlc':'1798342130045-000000-g1-m10'}
    raw = json.dumps(head,separators=(',',':')).encode(); head_file = segment.parent.parent/'head.json'; head_file.write_bytes(raw); segment.write_bytes(data)
    row = {'origin':'g1-m10','headSha256':sha(raw),'head':head,'segments':[{'number':0,'bytes':len(data),'sha256':sha(data)}]}
    expected = {'version':1,'origins':[row]}; m = case['mutation']
    if m == 'missing-head': head_file.unlink()
    elif m == 'changed-head': head_file.write_bytes(raw+b' ')
    elif m == 'short': segment.write_bytes(data[:-1])
    elif m == 'misaligned':
        altered = data[:-1]+b'x'; segment.write_bytes(altered); row['segments'][0]['sha256'] = sha(altered)
    elif m == 'digest': row['segments'][0]['sha256'] = '0'*64
    elif m == 'tail': segment.write_bytes(data+b'extra\n')
    elif m == 'extra': segment.with_name('000000000001.jsonl').write_bytes(b'x\n')
    elif m == 'symlink': segment.unlink(); segment.symlink_to(head_file)
    elif m == 'count':
        head['events'] = 1; raw = json.dumps(head,separators=(',',':')).encode(); head_file.write_bytes(raw); row['headSha256'] = sha(raw)
    if m == 'none': manifest_for_check = expected
    original_read = os.read; fired = [False]
    def raced(fd, size):
        result = original_read(fd,size)
        if m == 'race' and not fired[0] and result == data:
            fired[0] = True; head_file.write_bytes(raw+b' ')
        return result
    root_fd = os.open(root,os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        os.read = raced
        try: allowed = prefix.verify(root_fd,expected,time.monotonic() + (-1 if m=='timeout' else 5))
        except (ValueError, OSError, TimeoutError): allowed = False
        if allowed != case['allowed']: raise AssertionError(case['name'])
    finally: os.read = original_read; os.close(root_fd)
(scratch/'manifest.json').write_text(json.dumps(manifest_for_check))
print(json.dumps({'cases':len(fixture['cases']),'scratch':str(scratch),'test':'synthetic-only','receipt':False}))
