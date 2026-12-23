"""🔗️ Writes the link lists with the original or with shortened symbol names. Usage: TM=<work folder> link.py orig|short"""
import sys,os,glob,hashlib,subprocess
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
import shorten
S=os.path.abspath(os.environ['TM'])
sysroot=subprocess.check_output(['rustc','+nightly-2026-07-20','--print','sysroot'],text=True).strip()
inputs=open(S+'/inputs.txt').read().split('\n')+sorted(glob.glob(sysroot+'/lib/rustlib/aarch64-apple-darwin/lib/*.rlib'))
roots=open(S+'/roots.txt').read().split() if os.path.exists(S+'/roots.txt') else []
def short(s):
    b=s.encode()
    if len(b)>80 and b.startswith((b'__R',b'___R',b'GCC_except')): return '__RH'+hashlib.sha1(b).hexdigest()
    if len(b)>80 and b'__R' in b: return b[:b.index(b'__R')].decode()+'__RH'+hashlib.sha1(b).hexdigest()
    return s
mode=sys.argv[1]
if mode=='short':
    os.makedirs(S+'/short',exist_ok=True); new=[]
    for i,p in enumerate(inputs):
        d=f'{S}/short/{i:03}-{os.path.basename(p)}'; shorten.write(p,d); new.append(d)
    inputs=new; roots=[short(r) for r in roots]
open(f'{S}/{mode}.rsp','w').write(''.join(f'-u\n{r}\n' for r in roots))
open(f'{S}/{mode}.files','w').write(''.join(p+'\n' for p in inputs))
print(mode,len(inputs),'inputs',round(sum(map(os.path.getsize,inputs))/2**30,2),'GiB',len(roots),'roots')
