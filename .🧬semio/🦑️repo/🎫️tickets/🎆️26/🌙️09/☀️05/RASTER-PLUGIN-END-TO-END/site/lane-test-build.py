"""🔬️ Diagnosis only: type-checks (metadata only, into the scratchpad) every package of the component's graph that has no finished library in the lane, against the lane's libraries."""
import json,os,re,subprocess,sys,glob,time
S=sys.argv[1]; LANE='/Users/ueli/.l/f252/x/p-1d6af6d1/m/u/l/pcadb07'
RUSTC=os.path.expanduser('~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc')
OUT='/private/tmp/p6/diagnose/out'; os.makedirs(OUT,exist_ok=True)
d=json.load(open(S+'/meta-now.json'))
packages={p['id']:p for p in d['packages']}; nodes={n['id']:n for n in d['resolve']['nodes']}
start=[i for i,p in packages.items() if p['name']=='semio-hub-raster-component'][0]
def wanted(kinds): return any(k['kind'] is None and (k['target'] is None or ('wasm' in k['target'] and 'not(' not in k['target']) or (k['target'].startswith('cfg(not(') and 'wasm' not in k['target'])) for k in kinds)
def target(package):
    for t in package['targets']:
        if any(x in t['crate_types'] for x in ('lib','rlib','cdylib','proc-macro')): return t
libraries={}
for root,kind in ((LANE+'/wasm32-wasip2/release/build','wasm'),(LANE+'/release/build','host')):
    for folder in glob.glob(root+'/*/*/out'):
        unit=folder.split('/')[-2]
        for path in glob.glob(folder+'/lib*'):
            m=re.match(r'lib(.+)-([0-9a-f]{16})\.(rmeta|rlib|dylib)$',os.path.basename(path))
            if m and m.group(2)==unit:
                rank={'rmeta':1,'rlib':2,'dylib':3}[m.group(3)]
                key=(kind,folder.split('/')[-3],m.group(1))
                if key not in libraries or libraries[key][0]<rank: libraries[key]=(rank,path)
def library(identity):
    package=packages[identity]; t=target(package); name=t['name'].replace('-','_')
    kind='host' if 'proc-macro' in t['crate_types'] else 'wasm'
    hit=libraries.get((kind,package['name'],name))
    return hit[1] if hit else None
order=[];seen=set()
def visit(identity):
    if identity in seen: return
    seen.add(identity)
    if 'proc-macro' not in target(packages[identity])['crate_types']:
        for dep in nodes[identity]['deps']:
            if wanted(dep['dep_kinds']): visit(dep['pkg'])
    order.append(identity)
visit(start)
names={'semio-plugin-mounted-owner','semio-plugin-instance-jobs','semio-s-artifact-raster-raster-import-ingress','semio-s-artifact-raster-raster-fault-notices'}
rev={i for i in order if packages[i]['name'] in names}
for i in order:
    if 'proc-macro' not in target(packages[i])['crate_types'] and any(x['pkg'] in rev and wanted(x['dep_kinds']) for x in nodes[i]['deps']): rev.add(i)
missing=[i for i in order if i in rev and (library(i) is not None or packages[i]['name']=='semio-hub-raster-component')]
print(len(missing),'packages to rebuild',flush=True)
checked={};failed=set()
searches=[]
for folder in glob.glob(LANE+'/wasm32-wasip2/release/build/*/*/out')+glob.glob(LANE+'/release/build/*/*/out'): searches+=['-L','dependency='+folder]
searches+=['-L','dependency='+OUT]
open(OUT+'/search.args','w').write('\n'.join(searches))
import concurrent.futures as cf
def one(identity):
    package=packages[identity]; t=target(package); name=t['name'].replace('-','_')
    blocked=[packages[x['pkg']]['name'] for x in nodes[identity]['deps'] if wanted(x['dep_kinds']) and x['pkg'] in failed]
    if blocked: failed.add(identity); print(f'SKIP {package["name"]}: needs failed {blocked}'); return
    externs=[];absent=[]
    for dep in nodes[identity]['deps']:
        if not wanted(dep['dep_kinds']): continue
        path=checked.get(dep['pkg']) or library(dep['pkg'])
        if path is None: absent.append(packages[dep['pkg']]['name'])
        else:
            for one in (path, path[:-5]+'.rmeta' if path.endswith('.rlib') else None):
                if one and os.path.exists(one): externs+=['--extern',f'{dep["name"]}={one}']
    if absent: print(f'NOTE {package["name"]}: no library for {absent}, left out')
    manifest=package['manifest_path'].replace('/private/tmp/p6/app/','/private/tmp/l2/')
    source=t['src_path'].replace('/private/tmp/p6/app/','/private/tmp/l2/')
    env=dict(os.environ,CARGO_MANIFEST_DIR=os.path.dirname(manifest),CARGO_PKG_NAME=package['name'],CARGO_PKG_VERSION=package['version'],CARGO_CRATE_NAME=name,SEMIO_BUILD_MODE='release')
    parts=package['version'].split('.')
    env.update(CARGO_PKG_VERSION_MAJOR=parts[0],CARGO_PKG_VERSION_MINOR=parts[1],CARGO_PKG_VERSION_PATCH=parts[2].split('-')[0],CARGO_PKG_DESCRIPTION=package.get('description') or '',CARGO_PKG_AUTHORS='')
    args=[RUSTC,'--crate-name',name,'--crate-type','cdylib' if 'cdylib' in t['crate_types'] else 'lib','--edition',t['edition'],source,'--emit=link' if 'cdylib' in t['crate_types'] else '--emit=metadata,link','-C','opt-level=s','-C','codegen-units=16','-C','debug-assertions=off','-C','overflow-checks=off','-Z','share-generics=yes','-Z','threads=0',*(['-C','strip=symbols','-C','link-arg=--max-memory=536870912','-C','link-arg=-zstack-size=8388608'] if 'cdylib' in t['crate_types'] else []),'--target','wasm32-wasip2','-C','extra-filename=-check','-C','metadata=check'+name,'-Zunstable-options','--cap-lints','allow','--check-cfg','cfg()','--out-dir',OUT,'@'+OUT+'/search.args']+externs
    built=library(identity)
    features=nodes[identity].get('features',[])
    if built:
        record=glob.glob(os.path.dirname(os.path.dirname(built))+'/fingerprint/lib-*.json')
        if record: features=json.loads(json.load(open(record[0]))['features'])
    for feature in features: args+=['--cfg',f'feature="{feature}"']
    began=time.time()
    run=subprocess.run(args,env=env,capture_output=True,text=True,cwd=os.path.dirname(manifest))
    if run.returncode==0:
        checked[identity]=f'{OUT}/lib{name}-check.rlib'; print(f'CLEAN {package["name"]} {time.time()-began:.0f}s',flush=True)
    else:
        failed.add(identity); print(f'FAIL {package["name"]} {time.time()-began:.0f}s',flush=True); open(f'{OUT}/{name}.err','w').write(run.stderr); print(run.stderr[:2500],flush=True)

wanted_set=set(missing);done=set();running={}
with cf.ThreadPoolExecutor(max_workers=8) as pool:
    while len(done)<len(missing):
        for i in missing:
            if i in done or i in running.values(): continue
            if all(x['pkg'] in done for x in nodes[i]['deps'] if x['pkg'] in wanted_set and wanted(x['dep_kinds'])): running[pool.submit(one,i)]=i
        finished,_=cf.wait(list(running),return_when=cf.FIRST_COMPLETED)
        for f in finished: f.result(); done.add(running.pop(f))
