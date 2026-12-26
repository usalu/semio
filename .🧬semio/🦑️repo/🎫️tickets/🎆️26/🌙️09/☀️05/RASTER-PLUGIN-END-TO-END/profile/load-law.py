"""🚚️ Builds `load-law.rs` against raster-build's finished wasm libraries, rebuilding only what differs, and runs it.

usage: python3 -I load-law.py <tree> <output folder> [side ...]"""
import os,re,subprocess,sys,time,shutil
HERE=os.path.dirname(os.path.abspath(__file__)); TREE,OUT=sys.argv[1],os.path.abspath(sys.argv[2]); SIDES=sys.argv[3:]
ROOTS=['semio-s-artifact-raster-raster-mutations','semio-s-artifact-raster-raster-mutations-pixels','semio-s-artifact-raster-raster-model','semio-os-kernel','semio-framework-value']
CHECK='/private/tmp/p6/diagnose-x/content-check.py'
text=open(CHECK).read()
def rep(a,b):
    global text
    assert text.count(a)==1,('content-check.py changed',a); text=text.replace(a,b)
rep("TREE,OUT=sys.argv[1].rstrip('/'),os.path.abspath(sys.argv[2]); calibrate=[]; wanted=sys.argv[3:]; CHECK=True",f"TREE,OUT={TREE!r}.rstrip('/'),{OUT!r}; calibrate=[]; wanted={ROOTS!r}; CHECK=False")
rep("'--emit=metadata',","'--emit=link','-C','codegen-units=16','-C','embed-bitcode=no',")
rep("built[u['id']]=f'{OUT}/lib{name}{suffix}.rmeta'","built[u['id']]=f'{OUT}/lib{name}{suffix}.rlib'")
rep("if not todo: sys.exit(","if False: sys.exit(")
# a rerun keeps the libraries it has already built in the output folder unless RESUME is off
if os.environ.get('RESUME')!='off':
    rep("    args=[RUSTC,'--crate-name',name,'--crate-type','lib'","""    made=f'{OUT}/lib{name}{suffix}.rlib'
    if os.path.exists(made): built[u['id']]=made; continue
    args=[RUSTC,'--crate-name',name,'--crate-type','lib'""")
text+=f'''
wasm=[u for u in order if u['kind']=='wasm']
def lib(u): return built.get(u['id']) or f'{{LIBS}}/lib{{u["name"]}}-x{{u["hash"]}}.rlib'
externs=[]
for name in ['semio_framework_value','semio_os_kernel','semio_s_artifact_raster_raster_model','semio_s_artifact_raster_raster_mutations','semio_s_artifact_raster_raster_mutations_pixels']:
    found=[u for u in wasm if u['name']==name]; assert found,name
    externs+=['--extern',f'{{name}}={{lib(found[0])}}']
program=OUT+'/load-law.wasm'
args=[RUSTC,'--crate-name','load_law','--crate-type','bin','--edition','2021',{HERE!r}+'/load-law.rs','--emit=link','-C','opt-level=3','-C','debug-assertions=off','-C','overflow-checks=off','-Z','share-generics=yes','--target','wasm32-wasip2','-C','link-arg=-zstack-size=8388608','-o',program,'@'+OUT+'/search.args']+externs
run=subprocess.run(args,capture_output=True,text=True)
if run.returncode: print('FAIL load-law'); print(run.stderr[:8000]); sys.exit(1)
print('LINKED',program,flush=True)
'''
os.makedirs(OUT,exist_ok=True)
driver=OUT+'/build.py'; open(driver,'w').write(text)
started=time.time()
if subprocess.run(['python3','-I',driver]).returncode: sys.exit(1)
print(f'built in {time.time()-started:.0f} s',flush=True)
jco=os.environ.get('JCO') or '/Users/ueli/Documents/semio/node_modules/.bin/jco'
sys.exit(subprocess.run([jco,'run',OUT+'/load-law.wasm',*SIDES],timeout=600).returncode)
