import json,runpy,subprocess
from pathlib import Path
here=Path(__file__).resolve().parent
helper=runpy.run_path(str(here/'check-cached-native.py'))
build=here/'🗑️generated/coverage-native-target/b/debug/build'
index={}
for p in build.glob('*/*/fingerprint/lib-*'):
 if not p.suffix and p.stat().st_size==16:
  try:index[int.from_bytes(bytes.fromhex(p.read_text().strip()),'little')]=p
  except ValueError:pass
sig=build/'serde_json/53bef80f7cb4879c/fingerprint/lib-serde_json'
dirs=helper['dependency_graph'](sig,index)
rlib=sig.parent.parent/'out/libserde_json-53bef80f7cb4879c.rlib'
out=here/'🗑️generated/heavy-headroom-rust'
cmd=['rustc','--edition=2021',str(here/'heavy-headroom-rust.rs'),'--crate-name','heavy_headroom','--extern',f'serde_json={rlib.with_suffix(".rmeta")}','-o',str(out)]
cmd += ['--extern',f'serde_json={rlib}','-Awarnings']
dirs.add(rlib.parent)
for d in dirs:cmd+=['-L',f'dependency={d}']
subprocess.run(cmd,check=True)
actual=json.loads(subprocess.check_output([out],text=True))
expected=json.loads(subprocess.check_output(['python3',here/'heavy-headroom-oracle.py'],text=True))
assert actual==expected,(actual,expected)
print(json.dumps(actual,sort_keys=True))
