from collections import Counter
from hashlib import sha256
import json, os, pathlib, subprocess, sys, tempfile

binary,scratch=sys.argv[1:]

def key(raw):
    return sha256(raw).hexdigest()

def expected(here, there):
    left,right=Counter(here.decode().split('\n')),Counter(there.decode().split('\n'))
    only_here={line[3:] for line in (left-right)}
    only_there={line[3:] for line in (right-left)}
    return dict(files=len(only_here|only_there),onlyHere=len(only_here-only_there),onlyThere=len(only_there-only_here))

with tempfile.TemporaryDirectory(prefix='tree-witness-',dir=scratch) as root:
    root=pathlib.Path(root)
    store=root/'source'
    (root/'.cache'/'f').mkdir(parents=True)
    env={k:v for k,v in os.environ.items() if k!='SEMIO_MACHINE_STATE_DIRECTORY'}
    def path(origin):
        file=store/'v1'/'origins'/origin/'view.txt'
        file.parent.mkdir(parents=True,exist_ok=True)
        return file
    here=' M lib/🧬.txt\n M src/common\n M zz\n M zz'.encode()
    there=' D lib/🧬.txt\n M src/common\n M yy\n M zz'.encode()
    path('g1-own').write_bytes(here)
    file=path('g1-peer');file.write_bytes(there)
    def read(wanted):
        plan=dict(workspace=str(root),reference=dict(origin='g1-own',digest=key(here)),targets=[dict(origin='g1-peer',digest=key(wanted)),dict(origin='g1-missing',digest=key(wanted))])
        child=subprocess.run([binary,'--read-fleet','replica-views',str(store),'1796305200000'],input=json.dumps(plan).encode(),capture_output=True,env=env,timeout=8)
        frames=[json.loads(line) for line in child.stdout.splitlines()]
        assert child.returncode==0 and frames[-1]=={'type':'complete','complete':True},frames
        return {row['origin']:row for row in frames if row.get('type')=='view'}
    first=read(there)
    assert first['g1-peer']['difference']==expected(here,there) and first['g1-peer']['reused']==False
    warm=read(there)
    assert warm['g1-peer']['difference']==expected(here,there) and warm['g1-peer']['reused']==True and warm['g1-missing']['difference']==None
    stats=file.stat()
    edited=there.replace(b'yy',b'zz')
    file.write_bytes(edited)
    os.utime(file,ns=(stats.st_atime_ns,stats.st_mtime_ns))
    assert read(there)['g1-peer']['difference']==None
    changed=read(edited)
    assert changed['g1-peer']['difference']==expected(here,edited)
    file.unlink()
    assert read(edited)['g1-peer']['difference']==None
    print(json.dumps({'cold':first['g1-peer']['difference'],'warmReused':True,'edited':changed['g1-peer']['difference'],'removed':True}))
