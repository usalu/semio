"""🔗️ One test link through the stage launcher: samples every compiler and linker process twice a second (resident size), writes the peak of each, of their sum and the memory left; stops the build below 5 GB available."""
import subprocess,time,re,sys,os,json,signal
SP='/private/tmp/claude-501/s/790779856170/scratchpad/';L='/Users/ueli/Documents/semio/';name=sys.argv[1];args=sys.argv[2:]
M='✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/Cargo.toml';P='semio-s-artifact-sourcing-curation-editor-tests'
def free():
    t=subprocess.run(['vm_stat'],capture_output=True,text=True).stdout;g=lambda k:int(re.search(k+r':\s+(\d+)',t)[1]);return (g('Pages free')+g('Pages inactive')+g('Pages speculative')+g('Pages purgeable'))*16384/2**20
def rows():
    out=subprocess.run(['ps','-axwwo','pid=,ppid=,rss=,args='],capture_output=True,text=True).stdout;r={}
    for l in out.splitlines():
        m=re.match(r'\s*(\d+)\s+(\d+)\s+(\d+)\s+(.*)',l)
        if m:r[int(m[1])]=(int(m[2]),int(m[3])/1024,m[4])
    return r
end=time.time()+7200
while free()<10240 and time.time()<end:time.sleep(10)
print(time.strftime('%H:%M:%S'),'start',name,'available',round(free()),'MB',flush=True);log=open(SP+f'link-{name}.log','w')
p=subprocess.Popen(['repo','stage','cargo',os.path.expanduser('~/.local/share/semio/strict-types-stage'),'--store=shared','--configuration=prototype','--language=en','--','test','--no-run','--locked','--manifest-path',M,'-p',P,*args],stdout=log,stderr=subprocess.STDOUT,cwd=L,env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off','SEMIO_OFFLOAD':'never'},start_new_session=True)
top={};whole=0;low=1e9;t0=time.time();link=[]
while p.poll() is None:
    r=rows();mine={p.pid};grew=True
    while grew:
        n={q for q,(pp,_,_) in r.items() if pp in mine}-mine;grew=bool(n);mine|=n
    s=0
    for q in mine:
        if q in r:
            _,mb,a=r[q];kind='linker' if re.search(r'rust-lld|ld64|/ld ',a[:400]) else 'rustc' if re.search(r'bin/rustc ',a) else None
            if kind:
                s+=mb;c=re.search(r'--crate-name (\S+)',a);k=(kind,q)
                if mb>top.get(k,(0,))[0]:top[k]=(mb,(c[1] if c else a[-60:])[:80],round(time.time()-t0))
    whole=max(whole,s);f=free();low=min(low,f)
    if f<5120:print('STOP: only',round(f),'MB available');os.killpg(p.pid,signal.SIGTERM);p.wait();break
    time.sleep(.5)
print(time.strftime('%H:%M:%S'),name,'exit',p.returncode,'seconds',round(time.time()-t0),'| compilers and linkers together at most',round(whole),'MB | lowest available',round(low))
for k,v in sorted(top.items(),key=lambda x:-x[1][0])[:12]:print('  ',k[0],round(v[0]),'MB',v[1],'at',v[2],'s')
t=open(SP+f'link-{name}.log',encoding='utf8',errors='replace').read()
for l in [x for x in t.split('\n') if '[capacity]' in x or 'admitted' in x or 'grown' in x][:12]:print('  booked:',l[:220])
print(*[x[:200] for x in t.split('\n') if re.search(r'^error|Executable|could not compile',x)][:6],sep='\n')
