"""🚦️ Lands stages one after the other with land-with-merge.py: waits for the driver in <pid file>, goes on only when its chain log ends with LANDED, and stops at the first stage that does not land.
Usage: python3 -I land-queue.py <name of the running landing> <stage>:<name>:<title>..."""
import os,subprocess,sys,time
os.environ["SEMIO_REPO_SELF_REINSTALL"]="off"
T=os.path.dirname(os.path.abspath(__file__));G=T+'/🗑️generated/day-1226';S=os.path.expanduser('~/.local/share/semio/')
note=lambda t:open(G+'/queue.log','a').write(time.strftime('%d. %H:%M:%S ')+t+'\n')
landed=lambda n:open(f'{G}/land-{n}.chain').read().strip().endswith('LANDED')
first=sys.argv[1];pid=open(f'{G}/land-{first}.pid').read().strip()
while subprocess.run(['ps','-p',pid],stdout=subprocess.DEVNULL).returncode==0: time.sleep(5)
if not landed(first): note(f'{first} did not land, queue stopped');sys.exit(1)
note(f'{first} landed')
for row in sys.argv[2:]:
    stage,name,title=row.split(':',2);note(f'{name} starts')
    p=subprocess.Popen(['/usr/bin/python3','-I',T+'/land-with-merge.py',S+stage,name,title],stdin=subprocess.DEVNULL,stdout=subprocess.DEVNULL,stderr=open(f'{G}/land-{name}.err','ab'));open(f'{G}/land-{name}.pid','w').write(str(p.pid));p.wait()
    if not landed(name): note(f'{name} did not land, queue stopped');sys.exit(1)
    note(f'{name} landed')
note('queue done')
