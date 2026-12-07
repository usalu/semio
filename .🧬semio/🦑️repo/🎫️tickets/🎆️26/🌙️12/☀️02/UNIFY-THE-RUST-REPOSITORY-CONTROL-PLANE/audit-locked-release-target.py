"""🔬 Audit current locked CLI graph and first-party source envelopes."""
import hashlib,json,os,pathlib,subprocess,sys
from urllib.parse import unquote
ticket=pathlib.Path(__file__).resolve().parent
root=pathlib.Path(sys.argv[2]).resolve(strict=True)
label=sys.argv[3]
assert label.isidentifier()
out=ticket/'🗑️generated'/label
out.mkdir(exist_ok=True)
tool=pathlib.Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin'
platform=sys.argv[1]
target={'windows':'x86_64-pc-windows-msvc','linux':'aarch64-unknown-linux-musl','macos':'aarch64-apple-darwin'}[platform]
arch='x86_64' if platform=='windows' else 'aarch64'
env=dict(os.environ,CARGO_HOME=str(ticket/'🗑️generated/cargo-home'),CARGO_TARGET_DIR=str(out/'target'),RUSTC=str(tool/'rustc'),RUSTC_WRAPPER='',RUSTC_WORKSPACE_WRAPPER='')
lock=out/f'{platform}-Cargo.lock'
lock.write_bytes((root/'Cargo.lock').read_bytes())
assert hashlib.sha256(lock.read_bytes()).digest()==hashlib.sha256((root/'Cargo.lock').read_bytes()).digest()
cmd=[str(tool/'cargo'),'-Z','unstable-options','build','--unit-graph','--locked','--offline','--release','--target',target,'-p','semio-framework-repo-cli','--bin','repo']
def run(cmd,**kwargs): return subprocess.run(cmd,check=True,timeout=180,**kwargs)
plan=run(cmd,cwd=root,env=env,stdout=subprocess.PIPE).stdout
(out/f'{platform}-graph.json').write_bytes(plan)
units=json.loads(plan)['units']; cache={}; cfg={}
for i,u in enumerate(units):
 if not u['pkg_id'].startswith('path+file:'):continue
 a=['--edition='+u['target']['edition']]
 for k in ('opt_level','panic','debuginfo','codegen_units','debug_assertions','overflow_checks'):
  v=u['profile'][k]
  if v is not None:a+=['-C'+k.replace('_','-')+'='+str(v).lower()]
 if 'proc-macro' in u['target']['kind']:a+=['--crate-type=proc-macro']
 if u['mode']=='test':a+=['--test']
 triple="aarch64-apple-darwin" if u["platform"] is None or u["mode"]=="run-custom-build" else target
 key=(triple,*a)
 if key not in cache:cache[key]=run([str(tool/'rustc'),'--print','cfg','--target',triple,*a],cwd=root,env=env,stdout=subprocess.PIPE,text=True).stdout.splitlines()
 cfg[i]=cache[key]
(out/f'{platform}-cfg.json').write_text(json.dumps(cfg))
assert hashlib.sha256(lock.read_bytes()).digest()==hashlib.sha256((root/'Cargo.lock').read_bytes()).digest(), 'live lock changed'
generated_map = ticket/'🗑️generated/native-envelope-gate/generated-map.json'
if len(sys.argv) > 4:
 release_log = pathlib.Path(sys.argv[4]).resolve(strict=True)
 generated = {}
 for line in release_log.read_text().splitlines():
  if not line.startswith('{'): continue
  try: row = json.loads(line)
  except json.JSONDecodeError: continue
  if row.get('reason') != 'build-script-executed': continue
  package_id = row['package_id']
  if not package_id.startswith('path+file://'): continue
  source, _, package = package_id.removeprefix('path+file://').partition('#')
  if not pathlib.Path(unquote(source)).is_relative_to(root): continue
  physical = pathlib.Path(row['out_dir']).resolve(strict=True)
  if not physical.is_dir(): raise ValueError(f'Generated output required: {physical}')
  generated[package.split('@', 1)[0]] = str(physical)
 if 'semio-framework-repo-cli' not in generated: raise ValueError('The registered producer has not yet reported actual CLI generated output')
 generated_map = out/f'{platform}-generated.json'
 generated_map.write_text(json.dumps(generated))
env.update(SEMIO_NATIVE_SOURCE_AUDIT_STRICT='1',SEMIO_ISOLATED_BUN=str(pathlib.Path.home()/'Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun'))
audit=[str(pathlib.Path.home()/'.local/bin/node'),'--import',str(ticket/'native-auditor-node-shim.mjs'),str(ticket/'audit-native-source-envelope.mjs'),str(out/f'{platform}-graph.json'),str(root),platform,arch,'--project-ui',str(out/f'{platform}-cfg.json'),str(generated_map)]
with (out/f'{platform}-audit.json').open('wb') as stdout, (out/f'{platform}-audit.stderr').open('wb') as stderr:
 result=subprocess.run(audit,cwd='/private/tmp',env=env,stdout=stdout,stderr=stderr,timeout=180)
print(json.dumps({'platform':platform,'target':target,'units':len(units),'path_units':len(cfg),'audit_exit':result.returncode,'lock_sha256':hashlib.sha256(lock.read_bytes()).hexdigest()}))
sys.exit(result.returncode)
