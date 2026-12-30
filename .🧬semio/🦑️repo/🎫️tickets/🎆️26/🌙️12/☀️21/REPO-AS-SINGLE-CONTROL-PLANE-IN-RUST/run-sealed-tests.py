import os,sys,subprocess,time,glob,signal
root='/Users/ueli/Documents/semio'
L=root+'/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/'
bun=root+'/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun'
out=sys.argv[1];os.makedirs(out,exist_ok=True)
files=sys.argv[2:]
if not files:
    for base in ['🏛️sealed','🧰️tool-setup/📋️report']:
        for d,_,fs in os.walk(L+base):
            for f in fs:
                p=os.path.join(d,f)
                if f.endswith('.test.ts') or f=='🟦️.ts' and '/🧪️tests' in d and '🧫️fixtures' not in d: files.append(p)
    files.sort()
env={k:v for k,v in os.environ.items() if not k.startswith('SEMIO_')}
with open(out+'/summary.txt','a') as s:
    for i,p in enumerate(files):
        rel=p[len(L):] if p.startswith(L) else p
        t=time.time();log=out+'/%03d.log'%i
        with open(log,'w') as l:
            c=subprocess.Popen(['nice',bun,'test','--timeout','60000',p],cwd=root,env=env,stdout=l,stderr=l,stdin=subprocess.DEVNULL,start_new_session=True)
            try: code=c.wait(300)
            except subprocess.TimeoutExpired:
                os.killpg(c.pid,signal.SIGKILL);code='timeout'
        tail=[x.strip() for x in open(log,errors='replace').read().split('\n') if x.strip().endswith((' pass',' fail')) and x.strip().split()[0].isdigit()]
        s.write('%03d %s %s %.0fs %s\n'%(i,code,' '.join(tail[-2:]),time.time()-t,rel));s.flush()
    s.write('DONE\n')
