"""🧪 Exercise workspace-inherited optional path dependency with offline Cargo metadata."""
import json
import os
import shutil
import subprocess
import tomllib
from pathlib import Path

ticket=Path(__file__).parent
fixture=json.loads((ticket/'block-workspace.vectors.json').read_text())
root=ticket/'🗑️generated'/'bw'
if root.exists(): raise RuntimeError('scratch already exists')
def put(path,text):
    path.parent.mkdir(parents=True,exist_ok=True)
    path.write_text(text)
def metadata():
    return subprocess.run(['repo','tools','exec','--light','cargo','--','metadata','--offline','--no-deps','--format-version','1','--manifest-path',str(root/'Cargo.toml')],text=True,capture_output=True,env={**os.environ,'SEMIO_LANGUAGE':'en'})
try:
    put(root/'Cargo.toml','[workspace]\nresolver = "2"\nmembers = ["hubs", "exchange"]\n')
    put(root/'hubs/Cargo.toml','[package]\nname="fixture-hubs"\nversion="0.1.0"\nedition="2021"\n[features]\nbrep-picker=["dep:semio-s-plugin-block-exchange"]\n[dependencies]\nsemio-s-plugin-block-exchange={workspace=true,optional=true}\n')
    put(root/'hubs/src/lib.rs','')
    put(root/'exchange/Cargo.toml','[package]\nname="semio-s-plugin-block-exchange"\nversion="0.1.0"\nedition="2021"\n')
    put(root/'exchange/src/lib.rs','')
    first=metadata(); assert first.returncode!=0 and fixture['expectMissing'] in first.stderr, first.stderr
    parent=(root/'Cargo.toml').read_text()+fixture['entry']; put(root/'Cargo.toml',parent)
    parsed=tomllib.loads(parent); assert parsed['workspace']['dependencies'][fixture['package']]['path']=='exchange'
    second=metadata(); assert second.returncode==0, second.stderr
    line=next(line for line in second.stdout.splitlines() if line.startswith('{"packages":'))
    result=json.loads(line); hubs=next(p for p in result['packages'] if p['name']=='fixture-hubs'); dep=next(d for d in hubs['dependencies'] if d['name']==fixture['expectMetadataDependency'])
    assert dep['optional'] and Path(dep['path']).resolve()==(root/'exchange').resolve()
    print('PASS: missing inherited optional dependency fails; declared workspace path resolves with Cargo')
finally:
    shutil.rmtree(root,ignore_errors=True)
