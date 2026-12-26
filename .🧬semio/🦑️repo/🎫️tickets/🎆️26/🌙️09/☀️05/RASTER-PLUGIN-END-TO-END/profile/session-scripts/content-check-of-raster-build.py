"""🔬️ Diagnosis only: rebuilds the raster component from one changed tree against the finished site lane (read only), one rustc at a time."""
import filecmp,glob,json,os,re,shutil,subprocess,sys,time
TREE,OUT=sys.argv[1].rstrip('/'),os.path.abspath(sys.argv[2]); calibrate=[]; wanted=sys.argv[3:]; CHECK=True
LIBS='/private/tmp/p6/diagnose-x/out12'
import hashlib
if not os.path.isdir(TREE): sys.exit(f'ERROR: the tree folder {TREE} does not exist: nothing was checked')
if not os.path.isfile(LIBS+'/sources.json'): sys.exit(f'ERROR: no finished libraries with a source record in {LIBS}: nothing was checked')
BUILT=json.load(open(LIBS+'/sources.json'))
def stale(path):
    return not os.path.isfile(path) or BUILT.get(path[len(TREE)+1:])!=hashlib.sha256(open(path,'rb').read()).hexdigest()
SNAPSHOT='/Users/ueli/.l/f252/c/16dadbf6cb9c/.cache/w/cc4f6297ab'
HUB='/Users/ueli/.l/f252/c/16dadbf6cb9c/🌎️hub'
L='/Users/ueli/.l/f252/x/p-1d6af6d1/m/u/l/p230fe3'
RUSTC=os.path.expanduser('~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc')
META='/private/tmp/claude-501/s/268236111791/scratchpad/meta-now.json'
os.makedirs(OUT,exist_ok=True)
C=json.load(open(TREE+'/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/📋️constraints/🔣️.json'))
levels={r['package']:r['optLevel'] for r in C['groups'][C['owners']['🌎️hub/Cargo.toml']]['wasm']}
print('opt overrides',len(levels))
packages={}
for p in json.load(open(META))['packages']: packages.setdefault(p['name'],[]).append(p)
units={}
for root,kind in ((L+'/wasm32-wasip2/release/build','wasm'),(L+'/release/build','host')):
    for record in glob.glob(root+'/*/*/fingerprint/lib-*.json'):
        base=record[:-5]; unit=os.path.dirname(os.path.dirname(record)); name=os.path.basename(base)[4:]
        value=int.from_bytes(bytes.fromhex(open(base).read().strip()),'little')
        units[value]=dict(dir=unit,kind=kind,name=name,hash=os.path.basename(unit),package=unit.split('/')[-2],record=json.load(open(record)),id=value)
def split(line): return [t.replace('\\ ',' ') for t in re.split(r'(?<!\\) ',line) if t]
def depinfo(u):
    if 'sources' in u: return
    path=glob.glob(f'{u["dir"]}/out/*{u["name"]}-{u["hash"]}.d') or glob.glob(f'{u["dir"]}/out/{u["name"]}.d')
    text=open(path[0]).read().split('\n')
    u['sources']=split(text[0].split(': ',1)[1])
    u['env']=dict(l[len('# env-dep:'):].split('=',1) for l in text if l.startswith('# env-dep:') and '=' in l)
def mine(path):
    m=re.match(r'.*/\.cache/w/[0-9a-f]+/(.*)',path)
    if m: return TREE+'/'+os.path.normpath(m[1])
    return path if path.startswith('/') else TREE+'/🌎️hub/'+path
start=[u for u in units.values() if u['name']=='semio_hub_raster_component' and u['kind']=='wasm']
assert len(start)==1
order=[];seen=set()
def visit(u):
    if u['id'] in seen: return
    seen.add(u['id'])
    u['deps']=[(n,units[h]) for _,n,_,h in u['record']['deps'] if n!='build_script_build']
    for _,d in u['deps']: visit(d)
    order.append(u)
visit(start[0])
assert not any(u['package']=='semio-framework-surface-paint' for u in order)

def current(source):
    if not source.startswith('/'): source=HUB+'/'+source
    return mine(source)
for u in order:
    depinfo(u)
    u['changed']=[current(s) for s in u['sources'] if current(s).startswith(TREE+'/') and stale(current(s))]
dirty={u['id'] for u in order if u['kind']=='wasm' and u['changed']}
for u in order:
    if u['kind']=='wasm' and any(d['id'] in dirty for _,d in u['deps']): dirty.add(u['id'])
todo=[u for u in order if u['id'] in dirty]
if wanted: 
    named=[u for u in todo if u['package'] in wanted]
    keep=set(); stack=list(named)
    while stack:
        u=stack.pop()
        if u['id'] in keep: continue
        keep.add(u['id']); stack+=[d for _,d in u['deps'] if d['id'] in dirty]
    print('not in the component graph or unchanged:',sorted(set(wanted)-{u['package'] for u in named}))
    todo=[u for u in todo if u['id'] in keep]
if not todo: sys.exit('ERROR: 0 crates to check: no source of the component graph differs from what the libraries were built from (test crates and new crates are not in the graph): nothing was checked')
print(len(todo),'crates to check:',[u['package'] for u in todo][:60],flush=True)
with open(OUT+'/search.args','w') as f:
    for d in [OUT,LIBS]+glob.glob(L+'/release/build/*/*/out'): f.write(f'-L\ndependency={d}\n')
built={}
for index,u in enumerate(todo):
    if shutil.disk_usage('/private/tmp').free/2**30<12: sys.exit('STOP: less than 12 GiB free')
    name=u['name']; package=packages[u['package']][0]
    target=[t for t in package['targets'] if any(x in t['crate_types'] for x in ('lib','rlib','cdylib'))][0]
    manifest=package['manifest_path'].replace('/private/tmp/p6/app/',TREE+'/'); edition=target['edition']; source=current(u['sources'][0])
    if '/registry/' in source:
        folder=os.path.dirname(source)
        while not os.path.exists(folder+'/Cargo.toml'): folder=os.path.dirname(folder)
        manifest=folder+'/Cargo.toml'
    version=package['version']; parts=version.split('.')
    env=dict(os.environ,SEMIO_BUILD_MODE='release'); env.update(u['env'])
    env.update(CARGO_MANIFEST_DIR=os.path.dirname(manifest),CARGO_PKG_NAME=package['name'],CARGO_PKG_VERSION=version,CARGO_CRATE_NAME=name,CARGO_PKG_VERSION_MAJOR=parts[0],CARGO_PKG_VERSION_MINOR=parts[1],CARGO_PKG_VERSION_PATCH=parts[2].split('-')[0],CARGO_PKG_DESCRIPTION=package.get('description') or '',CARGO_PKG_AUTHORS='')
    externs=[]
    for alias,d in u['deps']:
        if d['id'] in built: path=built[d['id']]
        elif d['kind']=='wasm': path=f'{LIBS}/lib{d["name"]}-x{d["hash"]}.rlib'
        else: path=(glob.glob(f'{d["dir"]}/out/lib{d["name"]}-{d["hash"]}.dylib') or glob.glob(f'{d["dir"]}/out/lib{d["name"]}-{d["hash"]}.rlib'))[0]
        externs+=['--extern',f'{alias}={path}']
    suffix='-x'+u['hash']
    args=[RUSTC,'--crate-name',name,'--crate-type','lib','--edition',edition,source,'--emit=metadata','-C','opt-level='+levels.get(u['package'],'s'),'-C','debug-assertions=off','-C','overflow-checks=off','-Z','share-generics=yes','--target','wasm32-wasip2','-C','extra-filename='+suffix,'-C','metadata='+suffix,'-Zunstable-options','--cap-lints','allow','--check-cfg','cfg()','--out-dir',OUT,'@'+OUT+'/search.args']+externs
    for feature in json.loads(u['record']['features']): args+=['--cfg',f'feature="{feature}"']
    run=subprocess.run(args,env=env,capture_output=True,text=True,cwd=os.path.dirname(manifest))
    if run.returncode: print(f'FAIL {u["package"]}'); print(run.stderr[:6000]); sys.exit(1)
    built[u['id']]=f'{OUT}/lib{name}{suffix}.rmeta'
    print(f'{index+1}/{len(todo)} {u["package"]} ok',flush=True)
print('CLEAN')
