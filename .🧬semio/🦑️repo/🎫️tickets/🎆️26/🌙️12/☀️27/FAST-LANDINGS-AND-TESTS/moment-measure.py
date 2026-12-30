"""📏️ Runs moment-time.ts and moment-ten-runs.ts from the test copy that still holds `promotion-survives-an-edit-stage`: takes the lock of that pool, compares every file of the stage in it, then measures. Usage: python3 -I moment-measure.py <out.jsonl>. Exit 0 measured, 3 no copy holds the stage or it is taken."""
import fcntl,glob,hashlib,json,os,subprocess,sys,time
D=os.path.dirname(os.path.abspath(__file__));H=os.path.expanduser('~/.local/share/semio/');S='promotion-survives-an-edit-stage';LIVE='/Users/ueli/Documents/semio';P=os.path.expanduser('~/.l/3f08/')
sha=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.isfile(p) else None
bun=max(glob.glob(os.path.expanduser('~/Library/Caches/semio/runtimes/bun/*/bun')),key=os.path.getmtime);paths=json.load(open(H+S+'/stage.json'))['bases'];held=None
for h in sorted(glob.glob(P+'pool-*.holder.json'),key=os.path.getmtime,reverse=True):
    pool=h[:-len('.holder.json')]
    if not all(sha(pool+'/'+p)==sha(H+S+'/tree/'+p) for p in paths):continue
    lock=os.open(pool+'.lock',os.O_RDWR)
    try:fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB);held=pool;break
    except OSError:os.close(lock)
if held is None:sys.exit(3)
env={k:v for k,v in os.environ.items() if not k.startswith('SEMIO_')};env.update(BUN_RUNTIME_TRANSPILER_CACHE_PATH='0',NO_COLOR='1',SEMIO_LANGUAGE='en');out=open(sys.argv[1],'a',encoding='utf8')
def run(name,args,limit):
    load=os.getloadavg()[0];began=time.time()
    try:r=subprocess.run([bun,D+'/'+name,*args],cwd='/tmp',env=env,capture_output=True,text=True,errors='replace',timeout=limit);code,text,tail=r.returncode,r.stdout,r.stderr[-400:]
    except subprocess.TimeoutExpired as e:code,text,tail='limit',(e.stdout or b'').decode('utf8','replace'),''
    out.write(json.dumps({'at':time.strftime('%T'),'tool':name,'args':args,'load':round(load,1),'exit':code,'seconds':round(time.time()-began,1),'rows':[json.loads(l) for l in text.split('\n') if l.startswith('{')],'tail':tail},ensure_ascii=False)+'\n');out.flush();print(name,args[1:],'exit',code,round(time.time()-began,1),'s, load',round(load,1),flush=True)
run('moment-time.ts',[held,LIVE,'cold','2'],900);run('moment-time.ts',[held,LIVE,'warm','2'],900)
run('moment-ten-runs.ts',[LIVE,'10'],600);run('moment-ten-runs.ts',[held,'10'],600)
