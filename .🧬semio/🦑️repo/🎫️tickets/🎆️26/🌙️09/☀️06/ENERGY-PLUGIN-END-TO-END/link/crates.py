"""🧩️ Rebuilds the crates that depend on a changed one, from the recorded unit graph and the finished lane, into its own folder."""
import glob,json,os,subprocess,sys,time
W='/Users/ueli/.frz/energy-link';OLD='/Users/ueli/.l/3f08/c/384936793c20';N='/Users/ueli/.frz/energy-tree';LANE='/Users/ueli/.frz/energy-lane-p98b3dd';OUT=W+'/crates';S='/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin'
SEED=('semio_s_artifact_energy_model_editor_window_model','semio_s_artifact_energy_model_editor_window_model_gestures','semio_s_artifact_energy_model_snapshot_state','semio_s_artifact_energy_model_mut_construction','semio_s_artifact_energy_model_snapshot_bridge','semio_s_artifact_energy_model_snapshot','semio_s_artifact_energy_model_diff','semio_s_plugin_energy_engine_sim','semio_s_artifact_energy_model_initialization','semio_s_artifact_energy_model_structure','semio_s_artifact_energy_model_session','semio_s_artifact_energy_model_editor_edit','semio_s_artifact_energy_model_editor_panels','semio_s_artifact_energy_model_editor_commands','semio_s_artifact_energy_model_io')
u=json.load(open('/Users/ueli/.frz/energy-last-run/l/unit-graph-prototype-00.json'))['units']
R={i for i,x in enumerate(u) if x['target']['name'] in SEED and x['mode']=='build'}
while True:
    n=R|{i for i,x in enumerate(u) if any(d['index'] in R for d in x['dependencies'])}
    if n==R: break
    R=n
R={i for i in R if 'cdylib' not in u[i]['target']['kind']}
order=[]
def visit(i):
    if i in order: return
    for d in u[i]['dependencies']:
        if d['index'] in R: visit(d['index'])
    order.append(i)
for i in sorted(R): visit(i)
def built(i):
    x=u[i];name=x['target']['name'].replace('-','_')
    if i in R: return f'{OUT}/lib{name}.rlib'
    host=x['platform'] is None; ext='dylib' if 'proc-macro' in x['target']['kind'] else 'rlib'
    c=glob.glob(f'{LANE}/{"" if host else "wasm32-wasip2/"}prototype/build/*/*/out/lib{name}-*.{ext}')
    dirs=sorted({os.path.dirname(p) for p in c}); return sorted(c)[0] if len(dirs)==1 else ('?',name,x['features'],dirs)
libs=sorted({os.path.dirname(p) for p in glob.glob(f'{LANE}/wasm32-wasip2/prototype/build/*/*/out/*.rlib')} | {os.path.dirname(p) for p in glob.glob(f'{LANE}/prototype/build/*/*/out/*.dylib')})
mine={u[i]['target']['name'] for i in R}
libs=[d for d in libs if not any(os.path.basename(p).split('-')[0][3:] in mine for p in glob.glob(d+'/*.rlib'))]
def call(i):
    x=u[i];t=x['target'];p=x['profile'];a=['--crate-name',t['name'],'--edition='+t['edition'],t['src_path'].replace(OLD,N),'--crate-type','lib','--emit=metadata,link','-Z','embed-metadata=no','--cap-lints','allow','-C','opt-level='+p['opt_level'],'-C','linker-plugin-lto','-C','codegen-units=%d'%p['codegen_units'],'-C','debug-assertions=on','--remap-path-scope=object',f'--remap-path-prefix={N}/🌎️hub=.',f'--remap-path-prefix={N}=/semio','-C','metadata=energy2-'+t['name'],'--out-dir',OUT,'--target','wasm32-wasip2','-L','dependency='+OUT]
    for f in x['features']: a+=['--cfg',f'feature="{f}"']
    for d in libs: a+=['-L','dependency='+d]
    bad=[]
    for d in x['dependencies']:
        y=u[d['index']]
        if y['mode']=='run-custom-build': bad.append(('build script',y['pkg_id'][-60:])); continue
        b=built(d['index'])
        if isinstance(b,tuple): bad.append(b); continue
        for q in dict.fromkeys((b,b[:-5]+'.rmeta' if b.endswith('.rlib') else b)): a+=['--extern',d['extern_crate_name']+'='+q]
    return a,bad
print(len(order),'crates,',len(libs),'folders'); os.makedirs(OUT,exist_ok=True); os.makedirs(W+'/tmp',exist_ok=True)
part=os.environ.get('PART'); order=[i for i in order if part is None or (u[i]['target']['name']=='semio_hub_energy')==(part=='hub')]
LARGE={'semio_s_artifact_energy_model_mutations','semio_hub_energy','semio_s_artifact_energy_model_snapshot'}
def build(i):
    a,_=call(i); name=u[i]['target']['name']
    if os.path.exists(f'{OUT}/lib{name}.rlib') and '--all' not in sys.argv: return name,0,0
    m=os.path.dirname(u[i]['target']['src_path'].split('/../..')[0] if '/../..' in u[i]['target']['src_path'] else os.path.dirname(u[i]['target']['src_path'])+'/x').replace(OLD,N)
    m=u[i]['target']['src_path'].split('/../../')[0].replace(OLD,N) if '/../../' in u[i]['target']['src_path'] else os.path.dirname(u[i]['target']['src_path']).replace(OLD,N)
    env={k:v for k,v in os.environ.items() if not k.startswith(('SEMIO_','CARGO','RUST'))}
    env.update(CARGO=S+'/bin/cargo',CARGO_CRATE_NAME=name,CARGO_MANIFEST_DIR=m,CARGO_MANIFEST_PATH=m+'/Cargo.toml',CARGO_PKG_NAME=name.replace('_','-'),CARGO_PKG_VERSION='0.1.0',CARGO_PKG_VERSION_MAJOR='0',CARGO_PKG_VERSION_MINOR='1',CARGO_PKG_VERSION_PATCH='0',CARGO_PKG_VERSION_PRE='',CARGO_PKG_AUTHORS='',CARGO_PKG_DESCRIPTION='',CARGO_PKG_HOMEPAGE='',CARGO_PKG_LICENSE='',CARGO_PKG_LICENSE_FILE='',CARGO_PKG_README='',CARGO_PKG_REPOSITORY='',CARGO_PKG_RUST_VERSION='',RUSTC_BOOTSTRAP='1',TMPDIR=W+'/tmp',PATH=S+'/bin:/usr/bin:/bin')
    assert os.path.exists(m+'/Cargo.toml'),m
    for e in('rlib','rmeta'):
        if os.path.exists(f'{OUT}/lib{name}.{e}'): os.remove(f'{OUT}/lib{name}.{e}')
    if name in LARGE: a.append('-Zno-parallel-backend')
    r=f'{W}/tmp/{name}.rsp'; open(r,'w').write('\n'.join(a)); t=time.time()
    e=subprocess.run([S+'/bin/rustc','@'+r],cwd=N+'/🌎️hub',env=env,stderr=open(f'{W}/tmp/{name}.err','w')).returncode
    print(time.strftime('%T'),name,'exit',e,round(time.time()-t),'s',flush=True)
    return name,e,1

if '--check' in sys.argv:
    for i in order: a,bad=call(i); print(u[i]['target']['name'],len(a),'args open',bad)
    sys.exit()
from concurrent.futures import ThreadPoolExecutor,wait,FIRST_COMPLETED
todo=list(order); done=set(i for i in R if i not in order); running={}; failed=[]; jobs=int(os.environ.get('JOBS','3'))
with ThreadPoolExecutor(jobs) as pool:
    while todo or running:
        for i in list(todo):
            alone=u[i]['target']['name'] in LARGE
            if failed or len(running)>=jobs or running and (alone or any(u[k]['target']['name'] in LARGE for k in running.values())): break
            if all(d['index'] not in R or d['index'] in done for d in u[i]['dependencies']): todo.remove(i); running[pool.submit(build,i)]=i
        if not running: break
        for f in wait(running,return_when=FIRST_COMPLETED)[0]:
            i=running.pop(f); name,e,_=f.result()
            if e: failed.append(name)
            else: done.add(i)
for name in failed: print('FAILED',name); print(open(f'{W}/tmp/{name}.err').read()[:2500])
sys.exit(bool(failed))
