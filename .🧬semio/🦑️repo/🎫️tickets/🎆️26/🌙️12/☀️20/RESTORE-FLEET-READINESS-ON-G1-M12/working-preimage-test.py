"""🧪 Exercise anchored preimages and deterministic races in ticket scratch."""
import copy
import importlib.util
import json
import os
from pathlib import Path
import sys
import tempfile
import time

sys.dont_write_bytecode = True
here = Path(__file__).parent
def load(name,file):
    """📦 Load a ticket helper without generating bytecode."""
    spec = importlib.util.spec_from_file_location(name,here/file); module = importlib.util.module_from_spec(spec); spec.loader.exec_module(module); return module
reader = load('working_preimage','working-preimage.py'); gate = load('receive_admission','receive-admission.py')
fixture = json.loads((here/'working-preimage-cases.json').read_text())
admission = json.loads((here/'receive-admission-cases.json').read_text())['baseline']
scratch = Path(tempfile.mkdtemp(prefix='preimg-',dir=here/'🗑️generated'))
for case in fixture['cases']:
    root = scratch/case['name']; root.mkdir(); parent = root/'dir'; leaf = parent/'item'; kind = case['kind']
    if kind not in ('missing-parent','parent-symlink'): parent.mkdir()
    if kind == 'file': leaf.write_text(case['body']); leaf.chmod(case['mode'])
    elif kind == 'link': leaf.symlink_to(case['target'])
    elif kind == 'directory': leaf.mkdir()
    elif kind == 'fifo': os.mkfifo(leaf)
    elif kind == 'parent-symlink':
        elsewhere = root/'elsewhere'; elsewhere.mkdir(); (elsewhere/'item').write_text('outside'); parent.symlink_to(elsewhere,target_is_directory=True)
    fired = [False]
    def step(phase):
        hook = case.get('hook')
        if fired[0]: return
        if hook == 'replace-file' and phase == 'file-opened':
            fired[0] = True; leaf.rename(parent/'old'); leaf.write_text('newer\n')
        elif hook == 'mutate-file' and phase == 'content-read':
            fired[0] = True; leaf.write_text('HELLO\n')
        elif hook == 'replace-parent' and phase == 'file-opened':
            fired[0] = True; parent.rename(root/'old-parent'); parent.mkdir(); leaf.write_text('newer\n')
        elif hook == 'replace-link' and phase == 'link-read':
            fired[0] = True; leaf.unlink(); leaf.symlink_to('new-target')
        elif hook == 'create-absent' and phase == 'absent-seen':
            fired[0] = True; leaf.write_text('appeared')
    fd = os.open(root,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    try:
        try:
            deadline = float('nan') if case.get('deadlineNaN') else float('inf') if case.get('deadlineInfinity') else time.monotonic()+(-1 if case.get('expired') else 5)
            value = reader.read(fd,case.get('path','dir/item'),deadline,max_bytes=case.get('maxBytes',reader.MAX_BYTES),max_link_bytes=case.get('maxLinkBytes',reader.MAX_LINK_BYTES),on_step=step)
        except (ValueError,OSError,TimeoutError,UnicodeError):
            if not case.get('error'): raise
        else:
            if case.get('error') or value != case['expected']: raise AssertionError(case['name'])
            request = copy.deepcopy(admission['request']); request['path'] = 'dir/item'; request['winner']['path'] = 'dir/item'; request['working'] = value; request['expectedPreimage'] = copy.deepcopy(value)
            if gate.decide(request,admission['protectedPaths'],admission['expectedProtectedCount'])['decision'] != 'stage-only': raise AssertionError('normalized state not accepted by gate')
        if case.get('hook') and not fired[0]: raise AssertionError('race did not trigger')
        os.fstat(fd)
    finally: os.close(fd)
print(json.dumps({'cases':len(fixture['cases']),'scratch':str(scratch),'test':'synthetic-only','receipt':False}))
