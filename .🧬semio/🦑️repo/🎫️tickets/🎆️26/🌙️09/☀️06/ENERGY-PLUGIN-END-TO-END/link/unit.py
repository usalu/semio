"""🔬️ unit.py <source.rs> [extern crate…]: links one small test module against the rebuilt energy crates and runs its `unit` export in Bun."""
import json,os,re,subprocess,sys,glob
W='/Users/ueli/.frz/energy-link/'; S='/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin'
a=open(W+'tmp/semio_s_artifact_energy_model_diff.rsp').read().split('\n')
out=[]; skip=False
for i,x in enumerate(a):
    if skip: skip=False; continue
    if x in('--crate-name','--crate-type','--out-dir'): skip=True; continue
    if x.endswith('🦀️.rs') or x.startswith('--emit') or x.startswith('metadata=') : 
        if x.startswith('metadata=') and out[-1]=='-C': out.pop()
        continue
    out.append(x)
src=sys.argv[1]
have='\n'.join(out)
for name in sys.argv[2:]:
    if f'{name}=' in have: continue
    found=glob.glob(W+f'crates/lib{name}*.rlib') or glob.glob(f'/Users/ueli/.frz/energy-lane-p98b3dd/wasm32-wasip2/prototype/build/*/*/out/lib{name}-*.rlib')
    for path in (found[0],found[0].replace('.rlib','.rmeta')): out+=['--extern',f'{name}={path}']
lld=glob.glob(S+'/lib/rustlib/*/bin/rust-lld')[0]
out+=['--crate-name','unit','--crate-type','cdylib','--emit=link','-C','linker='+lld,'-C','linker-flavor=wasm-ld','-C','link-arg=--allow-undefined','-C','link-self-contained=no','-C','link-arg=-L'+S+'/lib/rustlib/wasm32-wasip2/lib/self-contained','-C','panic=abort','-o',W+'unit/unit.wasm',src]
open(W+'unit/unit.rsp','w').write('\n'.join(out))
env={**os.environ,'RUSTC_BOOTSTRAP':'1'}
r=subprocess.run([S+'/bin/rustc','@'+W+'unit/unit.rsp'],cwd='/Users/ueli/.frz/energy-tree/🌎️hub',env=env,capture_output=True,text=True)
print(r.stderr[-3500:]); sys.exit(r.returncode)
