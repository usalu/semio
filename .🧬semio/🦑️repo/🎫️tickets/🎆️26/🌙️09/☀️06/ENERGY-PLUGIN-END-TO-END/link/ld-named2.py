"""🔗️ Runs only the recorded linker call, without the level argument that wasm-component-ld hands on in a form rust-lld refuses."""
import os,subprocess,sys,time
W='/Users/ueli/.frz/energy-link';S='/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/aarch64-apple-darwin/bin'
a=open(W+'/linker-new.txt').read().split('\n'); a=a if '--lto-O' not in a else a[:a.index('--lto-O')]+a[a.index('--lto-O')+2:]
import glob,re; new={os.path.basename(p)[3:-5]:p for p in glob.glob(W+'/replaced/*.rlib')}; taken=set()
def swap(x):
    m=re.search(r'/lib([a-z0-9_]+)-[0-9a-f]{16}\.rlib$',x); n=m and m.group(1)
    if n in new: taken.add(n); return new[n]
    return x
a=[swap(x) for x in a]; print('replaced',sorted(taken)); assert taken==set(new)
files=[x for x in a if x.startswith('/') and x.endswith(('.o','.rlib','.a'))]; miss=[x for x in files if not os.path.exists(x)]
print(len(a),'args',len(files),'files, missing',len(miss),miss[:3],'output',a[a.index('-o')+1],flush=True)
if miss or '--check' in sys.argv: sys.exit(bool(miss))
t=time.time(); a=[x for x in a if x!='--strip-all']; a[a.index('-o')+1]=W+'/core2-named.wasm'; r=subprocess.run([S+'/wasm-component-ld']+a+['--skip-wit-component'],cwd=W,env=dict(os.environ,PATH=S+'/gcc-ld:'+S+':/usr/bin:/bin',TMPDIR=W+'/tmp'),stdout=open(W+'/ld.out','w'),stderr=open(W+'/ld-named2.err','w'))
print('linker exit',r.returncode,round(time.time()-t),'s'); sys.exit(r.returncode)
