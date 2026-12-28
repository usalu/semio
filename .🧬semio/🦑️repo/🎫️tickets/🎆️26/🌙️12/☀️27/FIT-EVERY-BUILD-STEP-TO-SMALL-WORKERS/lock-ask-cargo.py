"""Cargo's verdict on locks over the skeleton: fits / outdated / index lacks a package. The lock is compared before anything is downloaded; missing package files stop Cargo only after that."""
import subprocess,os,sys,re,concurrent.futures as F
H=os.path.expanduser('~');W='/private/tmp/claude-501/s/790779856170/scratchpad/skel';T=H+'/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/'
def one(w):
    r=subprocess.run(['nice',T+'cargo','metadata','--locked','--offline','--format-version','1','--manifest-path',w+'/Cargo.toml'],cwd=W+'/tree',env={'HOME':W+'/home','PATH':'/usr/bin:/bin','CARGO_HOME':W+'/home','RUSTC':T+'rustc'},stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,text=True);e=r.stderr
    if 'cannot update the lock file' in e or 'needs to be updated' in e:return w,'OUTDATED',''
    if r.returncode==0:return w,'fits (complete)',''
    if re.search(r'^error: failed to download `',e,re.M):return w,'fits',''
    return w,'?',' | '.join(x for x in e.split('\n') if x.strip() and not x.startswith('warning'))[:260]
if __name__=='__main__':
    with F.ThreadPoolExecutor(3) as p:
        for w,v,x in p.map(one,[l for l in (open(sys.argv[2],encoding='utf8').read().split('\n') if sys.argv[1]=='-f' else sys.argv[1:]) if l]):print(v,'|',w,x,flush=True)
