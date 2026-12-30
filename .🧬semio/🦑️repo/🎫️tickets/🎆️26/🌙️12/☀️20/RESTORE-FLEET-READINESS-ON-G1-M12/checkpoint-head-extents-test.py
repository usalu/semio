"""🧪 Exercise raw head and tail bindings on synthetic ticket scratch only."""
import copy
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
spec = importlib.util.spec_from_file_location('checkpoint_heads',here/'checkpoint-head-extents.py')
module = importlib.util.module_from_spec(spec); spec.loader.exec_module(module)
fixture = json.loads((here/'checkpoint-head-extents-cases.json').read_text())
baseline = json.loads((here/'recovery-checkpoint-cases.json').read_text())['baseline']
scratch = Path(tempfile.mkdtemp(prefix='head-ext-',dir=here/'🗑️generated'))
for case in fixture['cases']:
    root = scratch/case['name']; origin_dir = root/'v1/origins/g1-m10'; segment = origin_dir/'segments/000000000031.jsonl'; segment.parent.mkdir(parents=True)
    own = root/'v1/origins/g1-m12'; own.mkdir(); flat = root/'v1/heads'; flat.mkdir()
    data = b'{"path":"synthetic-a"}\n{"path":"synthetic-b"}\n'; segment.write_bytes(data)
    head = {'version':1,'segment':31,'bytes':len(data),'events':2,'hlc':'1798340000000-000001-g1-m10'}
    raw = json.dumps(head,separators=(',',':')).encode(); head_file = origin_dir/'head.json'; head_file.write_bytes(raw)
    doc = copy.deepcopy(baseline['document']); doc['heads']['g1-m10'] = {'kind':'head','sha256':hashlib.sha256(raw).hexdigest(),'segmentSha256':hashlib.sha256(data).hexdigest(),**{k:head[k] for k in ('segment','bytes','events','hlc')}}
    if case['mutation']=='none': (scratch/'manifest.json').write_text(json.dumps(doc))
    mutation = case['mutation']; roster = list(baseline['expected']['roster'])
    if mutation == 'short': segment.write_bytes(data[:-1])
    elif mutation == 'tail': segment.write_bytes(data+b'extra\n')
    elif mutation == 'head': head_file.write_bytes(raw+b' ')
    elif mutation == 'claim': doc['heads']['g1-m10']['bytes'] += 1
    elif mutation == 'member': del doc['heads']['g1-m12']
    elif mutation == 'origin-dir': own.rmdir()
    elif mutation == 'missing-head': head_file.unlink()
    elif mutation == 'missing-segment': segment.unlink()
    elif mutation == 'symlink': segment.unlink(); segment.symlink_to(head_file)
    elif mutation == 'empty-segment': (own/'segments').mkdir(); (own/'segments/000000000000.jsonl').write_bytes(b'x\n')
    elif mutation == 'empty-head': (own/'head.json').write_bytes(raw)
    elif mutation == 'empty-flat': (flat/'g1-m12_ambiguous').touch()
    elif mutation == 'extra': segment.with_name('000000000032.jsonl').write_bytes(b'x\n')
    elif mutation == 'alignment': segment.write_bytes(data[:-1]+b'x')
    elif mutation == 'content': segment.write_bytes(data.replace(b'synthetic-a',b'synthetic-z'))
    elif mutation == 'digest': doc['heads']['g1-m10']['segmentSha256'] = '0'*64
    elif mutation == 'fleet-23':
        for index in range(1,24):
            name = f'g1-m{index:02}'
            if name not in roster: roster.append(name); doc['heads'][name] = {'kind':'empty'}; (root/'v1/origins'/name).mkdir()
    elif mutation == 'aggregate':
        for index in range(8):
            name = f'g1-x{index}'; roster.append(name)
            doc['heads'][name] = {'kind':'head','sha256':'0'*64,'segmentSha256':'0'*64,'segment':0,'bytes':8*1024*1024,'events':1,'hlc':f'1798340000000-000001-{name}'}
    elif mutation == 'roster-33': roster.extend(f'g1-x{i}' for i in range(31))
    original_read = os.read; fired = [False]
    def raced(fd,size):
        value = original_read(fd,size)
        if mutation == 'race' and not fired[0] and value == data: fired[0] = True; head_file.write_bytes(raw+b' ')
        return value
    root_fd = os.open(root,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    try:
        os.read = raced
        try: allowed = module.verify(root_fd,doc,roster,time.monotonic()+5) == {'version':1,'verified':True,'origins':len(roster),'companions':0,'catchup':False}
        except (ValueError,OSError,TimeoutError) as error:
            if mutation == 'aggregate' and str(error) != 'aggregate segment limit': raise
            allowed = False
        if allowed != case['allowed']: raise AssertionError(case['name'])
    finally: os.read = original_read; os.close(root_fd)
print(json.dumps({'cases':len(fixture['cases']),'scratch':str(scratch),'test':'synthetic-only','receipt':False}))
