#!/usr/bin/env python3
"""🐘️ Resident memory of one native replica daemon on a read-only copy of the journals and a scratch tree of small files: after the start, at the first finished walk, after twenty idle minutes, and the peak.

memory-trial.py <program> <new scratch folder> <journals: a store's v1/origins> <paths> [--idle=<seconds>]
No seal of the program lies in the scratch store, so the daemon reads and walks but sends nothing. The scratch folder is left as it is; only what this run made lies in it.
"""
import os,shutil,signal,subprocess,sys,time

binary,S,journals,count=sys.argv[1],sys.argv[2],sys.argv[3],int(sys.argv[4])
idle=int(next((a.split('=',1)[1] for a in sys.argv[5:] if a.startswith('--idle=')),1200))
if os.path.exists(S):sys.exit('the scratch folder must be new')
free=lambda:shutil.disk_usage('/Users').free/2**30
need=count*4096/2**30+2*sum(os.path.getsize(os.path.join(r,f)) for r,_,fs in os.walk(journals) for f in fs)/2**30
print(f'{count} paths, about {need:.1f} GiB, {free():.0f} GiB free')
if free()-need<30:sys.exit('fewer than 30 GiB would stay free')
for d in ('home','tree','store/v1'):os.makedirs(f'{S}/{d}')
shutil.copytree(journals,f'{S}/store/v1/origins')
B=f'{S}/repo';shutil.copy(binary,B);os.chmod(B,0o755)
env={'HOME':f'{S}/home','PATH':'/usr/bin:/bin','TMPDIR':S,'SEMIO_REPO_SELF_REINSTALL':'off'}
def git(*a):subprocess.run(['/usr/bin/git','-C',f'{S}/tree','-c','core.hooksPath=/dev/null',*a],check=True,capture_output=True,env=env)
git('init','-q');git('config','core.fsmonitor','false');open(f'{S}/tree/.gitignore','w').write('.cache/\n')
for i in range(count):
 folder=f'{S}/tree/d{i//1000:04}'
 if i%1000==0:os.makedirs(folder,exist_ok=True)
 with open(f'{folder}/f{i%1000:03}.txt','w') as out:out.write(f'{i}\n')
done=subprocess.run([B,'--language=en','replica','join','--group','g1','--origin','scratch-memory','--store',f'{S}/store','--worktree',f'{S}/tree'],env=env,cwd=S,capture_output=True,text=True,timeout=1800)
if done.returncode:sys.exit(f'join failed: {done.stdout[-500:]}{done.stderr[-500:]}')
log=open(f'{S}/daemon.log','w')
daemon=subprocess.Popen([B,'--language=en','replica','run','--worktree',f'{S}/tree','--store',f'{S}/store'],env=env,cwd=S,stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
resident=lambda:int(subprocess.run(['/bin/ps','-o','rss=','-p',str(daemon.pid)],capture_output=True,text=True).stdout.strip() or 0)//1024
peak=0;begun=time.time();marks={};walked=None
try:
 while daemon.poll() is None:
  now=resident();peak=max(peak,now);age=time.time()-begun
  if age>=60 and 'after the start' not in marks:marks['after the start']=now
  if walked is None and ('"daemon.walk"' in open(f'{S}/daemon.log',errors='replace').read() or age>3600):walked=time.time();marks['after one full walk' if age<=3600 else 'after one hour without a finished walk']=now
  if walked and time.time()-walked>=idle:marks[f'after {idle//60} idle minutes']=now;break
  time.sleep(5)
finally:
 daemon.send_signal(signal.SIGTERM)
 try:daemon.wait(25)
 except subprocess.TimeoutExpired:os.killpg(daemon.pid,signal.SIGKILL);daemon.wait()
print({'peak MB':peak,**{k:f'{v} MB' for k,v in marks.items()},'seconds':int(time.time()-begun),'exit':daemon.returncode})
