"""🔬 Strict target and host unit source envelopes for one sealed release cut."""
import hashlib,json,os,pathlib,subprocess,sys
T=pathlib.Path(__file__).resolve().parent
R=pathlib.Path('/Volumes/semio-exec-proof/q/.cache/s/c1cb3be21f14')
G=T/'🗑️generated/native-envelope-c1cb'; G.mkdir(parents=True,exist_ok=True)
tool=pathlib.Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin'
platform=sys.argv[1]; target={'windows':'x86_64-pc-windows-msvc','linux':'aarch64-unknown-linux-musl'}[platform]
arch='x86_64' if platform=='windows' else 'aarch64';host='aarch64-apple-darwin'
lock=hashlib.sha256((R/'Cargo.lock').read_bytes()).hexdigest()
env=dict(os.environ,CARGO_HOME=str(T/'🗑️generated/cargo-home'),CARGO_TARGET_DIR=str(G/'target'),RUSTC=str(tool/'rustc'),RUSTC_WRAPPER='',RUSTC_WORKSPACE_WRAPPER='')
def run(cmd,**kw):return subprocess.run(cmd,check=True,timeout=180,**kw)
cmd=[str(tool/'cargo'),'-Z','unstable-options','build','--unit-graph','--locked','--offline','--release','--target',target,'-p','semio-framework-repo-cli','--bin','repo','--manifest-path',str(R/'Cargo.toml')]
plan=run(cmd,cwd=R,env=env,stdout=subprocess.PIPE).stdout;(G/f'{platform}-graph.json').write_bytes(plan)
units=json.loads(plan)['units'];cfg={};cache={}; triples={}
for i,u in enumerate(units):
 if not u['pkg_id'].startswith('path+file:'):continue
 triple=host if u['platform'] is None or u['mode']=='run-custom-build' else target
 flags=['--edition='+u['target']['edition']]
 for k in ('opt_level','panic','debuginfo','codegen_units','debug_assertions','overflow_checks'):
  value=u['profile'][k]
  if value is not None:flags+=['-C'+k.replace('_','-')+'='+str(value).lower()]
 if 'proc-macro' in u['target']['kind']:flags+=['--crate-type=proc-macro']
 if u['mode']=='test':flags+=['--test']
 key=(triple,*flags)
 if key not in cache:cache[key]=run([str(tool/'rustc'),'--print','cfg','--target',triple,*flags],cwd=R,env=env,stdout=subprocess.PIPE,text=True).stdout.splitlines()
 cfg[i]=cache[key];triples[i]=triple
(G/f'{platform}-cfg.json').write_text(json.dumps(cfg));(G/f'{platform}-triples.json').write_text(json.dumps(triples))
assert lock==hashlib.sha256((R/'Cargo.lock').read_bytes()).hexdigest()
log=T/'🗑️generated/routes/release_after_compact.log';mapping={};records=[]
for line in log.open():
 try:r=json.loads(line)
 except json.JSONDecodeError:continue
 if r.get('reason')!='build-script-executed' or not r.get('package_id','').startswith('path+'):continue
 package=r['package_id'].rsplit('#',1)[-1].split('@',1)[0];mapping[package]=r['out_dir'];records.append(r)
(G/'generated-map.json').write_text(json.dumps(mapping));(G/'build-script-records.json').write_text(json.dumps(records))
env.update(SEMIO_NATIVE_SOURCE_AUDIT_STRICT='1',SEMIO_ISOLATED_BUN=str(pathlib.Path.home()/'Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun'))
audit=[str(pathlib.Path.home()/'.local/bin/node'),'--import',str(T/'native-auditor-node-shim.mjs'),str(T/'audit-native-source-envelope.mjs'),str(G/f'{platform}-graph.json'),str(R),platform,arch,'--project-ui',str(G/f'{platform}-cfg.json'),str(G/'generated-map.json')]
with (G/f'{platform}-audit.json').open('wb') as out,(G/f'{platform}-audit.stderr').open('wb') as err:result=subprocess.run(audit,cwd='/private/tmp',env=env,stdout=out,stderr=err,timeout=240)
print(json.dumps({'platform':platform,'target':target,'host':host,'units':len(units),'path_units':len(cfg),'generated_packages':list(mapping),'audit_exit':result.returncode,'lock_sha256':lock}))
sys.exit(result.returncode)
