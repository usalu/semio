import json,os,subprocess,sys,tempfile,time
script=sys.argv[1];d=tempfile.mkdtemp(dir=sys.argv[2]);log=d+'/log';open(log,'w').close()
b=d+'/bin';os.makedirs(b);free=d+'/free';open(free,'w').write('1000')
open(b+'/repo','w').write(f'#!/bin/sh\necho "{{\\"availableMegabytes\\":$(cat {free})}}"\n');os.chmod(b+'/repo',0o755)
env={**os.environ,'HUB_SLOT_EXTRA_LOAD':'100000','HUB_SLOT_DIRECTORY':d+'/slots','PATH':b+':'+os.environ['PATH']}
def go(session,name,seconds=6):return subprocess.Popen([sys.executable,'-I',script,session,'sh','-c',f'echo {name} >> {log}; sleep {seconds}'],env=env,stdout=subprocess.DEVNULL)
P=[]
for i in range(6):P.append(go('greedy',f'g{i}'));time.sleep(.25)
time.sleep(3);first=open(log).read().split()
P.append(go('other','o0'));time.sleep(.3)
for p in P:p.wait(timeout=90)
order=open(log).read().split();print('memory short, started at once:',first);print('order:',order)
assert len(first)==3 and order[3]=='o0' and sorted(order)==sorted([f'g{i}' for i in range(6)]+['o0'])
open(free,'w').write('20000');open(log,'w').close();P=[]
for i in range(5):P.append(go('greedy',f'r{i}',5));time.sleep(.2)
time.sleep(3.5);n=len(open(log).read().split());print('memory free, started at once:',n);assert n==4
for p in P:p.wait(timeout=60)
assert subprocess.run([sys.executable,'-I',script,'--help'],env=env,capture_output=True).returncode==2
assert subprocess.run([sys.executable,'-I',script,'x'],env=env,capture_output=True).returncode==2
print('all right')
