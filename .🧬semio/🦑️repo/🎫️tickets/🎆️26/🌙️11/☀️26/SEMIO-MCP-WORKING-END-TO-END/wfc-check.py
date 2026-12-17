from pathlib import Path
import json,sys,os
root=Path(sys.argv[1]).resolve()
note='note' in sys.argv
graph=json.loads((root/('n-graph.json' if note else 'wfc-graph.json')).read_text())
units=graph['units']
import subprocess,collections
build='--build' in sys.argv
output=root/('note-build' if note else 'wfc-build' if build else 'wfc-check')
output.mkdir(exist_ok=True)
available=collections.defaultdict(list)
libs=root/'guest-libraries'
libs.mkdir(exist_ok=True)
for path in [*(root/'wasm-build/wasm32-wasip2/debug/build').glob('*/*/out/*.rlib'),*(root/'wasm-build/debug/build').glob('*/*/out/*.dylib')]:
    name=path.name[3:].split('-')[0]
    available[name].append(path)
    for file in ([path,path.with_suffix('.rmeta')] if path.suffix=='.rlib' else [path]):
        if file.exists() and not (libs/file.name).is_symlink():
            (libs/file.name).symlink_to(file)
resolved={Path(arg).parts[-2] for arg in json.loads((root/'semio_hub_note_component.json').read_text())['args'] if arg.startswith("dependency=")}
for name,files in list(available.items()):
    matching=[p for p in files if p.parent.parent.name in resolved]
    if matching:
        available[name]=matching
if build:
    libs=root/'wfc-input'
    libs.mkdir(exist_ok=True)
    for cached in libs.glob('lib*'):
        if cached.suffix in ('.rlib','.dylib'):
            available[cached.name[3:].split('-')[0]]=[cached]
    for name,paths in list(available.items()):
        pinned=[libs/file.name for file in paths if (libs/file.name).exists()]
        if pinned:
            available[name]=[max(pinned,key=lambda p:p.stat().st_mtime)]
            continue
        paths=[file for file in paths if file.exists()]
        if not paths:
            del available[name]
            continue
        selected=max(paths,key=lambda p:p.stat().st_mtime)
        for file in ([selected,selected.with_suffix('.rmeta')] if selected.suffix=='.rlib' else [selected]):
            if not (libs/file.name).exists():
                os.link(file,libs/file.name)
        available[name]=[libs/selected.name]
forced={i for i,u in enumerate(units) if note and u['platform']=='wasm32-wasip2' and u['target']['name']=='semio_framework_actor_retained_context'}
while forced:
    previous=len(forced)
    forced.update(i for i,u in enumerate(units) if any(d['index'] in forced for d in u['dependencies']))
    if previous==len(forced):break
checked={}
def resolve(i):
    if i in checked:
        return checked[i]
    u=units[i]
    target=u["target"]
    name=target["name"]
    if available[name] and i not in forced and not name.startswith('semio_s_artifact_wfc_3d'):
        return max(available[name],key=lambda p:p.stat().st_mtime)
    if 'wfc' not in name and not (note and name.startswith('semio_')):
        print('MISSING',name,flush=True)
        return None
    args=['rustc','--crate-name',name,'--edition='+target['edition'],target['src_path'],'--target','wasm32-wasip2','--crate-type=lib','--emit=metadata','--out-dir',str(output),'-Zthreads=1','-Ldependency='+str(output),'-Ldependency='+str(libs)]
    if build:
        if i in graph['roots']:
            args[args.index('--crate-type=lib')]='--crate-type=cdylib'
            args+=['-Zno-parallel-backend','-Cstrip=symbols','-Clink-arg=--max-memory=536870912','-Clink-arg=-zstack-size=8388608','-Clink-arg=--threads=1']
        args[args.index('--emit=metadata')]='--emit=metadata,link,dep-info'
        args+=['-Copt-level=s','-Cdebug-assertions=yes','-Ccodegen-units=16','-Cembed-bitcode=no','-Zshare-generics=yes','-Clto=off']
    ok=True
    for dep in u['dependencies']:
        path=resolve(dep['index'])
        if not path:
            ok=False
            continue
        if build and path.suffix=='.rlib':
            args+=['--extern',dep['extern_crate_name']+'='+str(path)]
        args+=['--extern',dep['extern_crate_name']+'='+str(path.with_suffix('.rmeta') if path.suffix=='.rlib' else path)]
    if not ok:
        checked[i]=None
        return None
    for flag in u['features']:
        args+=['--cfg','feature="'+flag+'"']
    product=output/('lib'+name+('.rlib' if build else '.rmeta'))
    if build and i in graph['roots']:
        product=output/(name+'.wasm')
    depinfo=output/(name+'.d')
    if build and product.is_file() and depinfo.is_file():
        sources=depinfo.read_text().splitlines()[0].split(': ',1)[1].split()
        dependencies=[Path(arg.partition('=')[2]) for n,arg in enumerate(args) if args[n-1]=='--extern']
        if all(f.is_file() and f.stat().st_mtime < product.stat().st_mtime for f in [*map(Path,sources),*dependencies]):
            checked[i]=product
            return product
    print('BUILD' if build else 'CHECK',name,flush=True)
    env=dict(os.environ,CARGO_PKG_VERSION='0.1.0',CARGO_PKG_NAME=name.replace('_','-'),CARGO_MANIFEST_DIR=target['src_path'].split('/🦀️rust/')[0]+'/🦀️rust')
    if build:
        with (output/(name+'.json')).open('w') as f:
            json.dump(args,f)
    result=subprocess.call(args,env=env)
    while result in (-15,-9,143,137):
        import time
        print("Interrupted",name,result,flush=True)
        time.sleep(10)
        result=subprocess.call(args,env=env)
    if result:
        print('FAILED',name,flush=True)
    checked[i]=None if result else product
    return checked[i]
target=graph['roots'][0]
if len(sys.argv)>2 and sys.argv[2]!='--build':
    target=next(i for i,u in enumerate(units) if u['target']['name']==sys.argv[2])
sys.exit(int(not resolve(target)))
