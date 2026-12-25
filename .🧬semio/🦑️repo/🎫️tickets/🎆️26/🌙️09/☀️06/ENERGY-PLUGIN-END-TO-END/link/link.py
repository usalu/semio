"""🔗️ Links semio_hub_energy_component from the finished lane with the recorded call, `lto=off` as for the lean components, output on the host."""
import os,shlex,subprocess,sys,time
W='/Users/ueli/.frz/energy-link';N='/Users/ueli/.l/3f08/c/384936793c20';S='/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin'
a=shlex.split(open('/Users/ueli/.frz/energy-last-run/component-command.txt').read()); i=a.index('rustc'); a=a[i+1:]
assert a.count('lto=thin')==1; a[a.index('lto=thin')]='lto=off'
LANE='/Users/ueli/.l/3f08/x/p-16c1dec9/m/u/l/p98b3dd'; COPY='/Users/ueli/.frz/energy-lane-p98b3dd'
a=[x.replace(LANE,COPY) for x in a]
a+=['-C','linker=/Users/ueli/.frz/energy-link/wasm-component-ld-shim','-C','linker-plugin-lto','-C','link-arg=--thinlto-jobs=2','-C','link-arg=--threads=2','-C','link-arg=--thinlto-cache-dir=/Users/ueli/.frz/energy-link/thinlto','-C','link-arg=--thinlto-cache-policy=cache_size_bytes=6g:prune_after=100h']
o=a.index('--out-dir'); a[o+1]=W+'/out'
m=N+'/🌎️hub/🧩️compositions/🔋️energy/🧩️component/📦️packages/🦀️rust'
v='0.1.0'
env={k:x for k,x in os.environ.items() if not k.startswith(('SEMIO_','CARGO','RUST'))}
env.update(CARGO=S+'/bin/cargo',CARGO_CRATE_NAME='semio_hub_energy_component',CARGO_MANIFEST_DIR=m,CARGO_MANIFEST_PATH=m+'/Cargo.toml',CARGO_PKG_NAME='semio-hub-energy-component',CARGO_PKG_VERSION=v,CARGO_PKG_VERSION_MAJOR='0',CARGO_PKG_VERSION_MINOR='1',CARGO_PKG_VERSION_PATCH='0',CARGO_PKG_VERSION_PRE='',CARGO_PKG_AUTHORS='',CARGO_PKG_DESCRIPTION='',CARGO_PKG_HOMEPAGE='',CARGO_PKG_LICENSE='',CARGO_PKG_LICENSE_FILE='',CARGO_PKG_README='',CARGO_PKG_REPOSITORY='',CARGO_PKG_RUST_VERSION='',CARGO_PRIMARY_PACKAGE='1',TMPDIR=W+'/tmp',PATH=S+'/bin:/usr/bin:/bin')
open(W+'/args.txt','w').write('\n'.join(a))
if '--check' in sys.argv:
    miss=[p for x in a for p in ([x.split('=',1)[1]] if x.startswith(('dependency=','native=')) or x.startswith('semio_') and '=/' in x else []) if not os.path.exists(p)]
    print(len(a),'args; missing paths',len(miss),miss[:3]); print([x for x in a if x.startswith(('lto','opt','codegen','strip','metadata'))]); sys.exit()
t=time.time(); f=open(W+'/args.rsp','w'); f.write('\n'.join(a)); f.close()
r=subprocess.run([S+'/bin/rustc','@'+W+'/args.rsp'],cwd=N+'/🌎️hub',env=env,stdout=open(W+'/stdout.log','w'),stderr=open(W+'/stderr.log','w'))
print('exit',r.returncode,round(time.time()-t),'s'); sys.exit(r.returncode)
