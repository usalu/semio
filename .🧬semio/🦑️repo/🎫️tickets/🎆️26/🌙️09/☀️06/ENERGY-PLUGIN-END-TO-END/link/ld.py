"""🔗️ Runs only the recorded linker call, without the level argument that wasm-component-ld hands on in a form rust-lld refuses."""
import os,subprocess,sys,time
W='/Users/ueli/.frz/energy-link';S='/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/aarch64-apple-darwin/bin'
a=open(W+'/linker-full.txt').read().split('\n'); i=a.index('--lto-O'); del a[i:i+2]; a.append('--wasm-ld-path='+W+'/lld-wrap')
files=[x for x in a if x.startswith('/') and x.endswith(('.o','.rlib','.a'))]; miss=[x for x in files if not os.path.exists(x)]
print(len(a),'args',len(files),'files, missing',len(miss),miss[:3],'output',a[a.index('-o')+1],flush=True)
if miss or '--check' in sys.argv: sys.exit(bool(miss))
t=time.time(); r=subprocess.run([S+'/wasm-component-ld']+a,cwd=W,env=dict(os.environ,PATH=S+'/gcc-ld:'+S+':/usr/bin:/bin',TMPDIR=W+'/tmp'),stdout=open(W+'/ld.out','w'),stderr=open(W+'/ld.err','w'))
print('linker exit',r.returncode,round(time.time()-t),'s'); sys.exit(r.returncode)
