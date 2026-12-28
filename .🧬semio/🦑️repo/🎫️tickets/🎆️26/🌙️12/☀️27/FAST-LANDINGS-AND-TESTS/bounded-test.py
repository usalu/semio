"""🧪️ Laws of `bounded.py`, with small memory: the exit passes through, above the memory and over the time only its own processes end, also detached ones, a signal ends them, nothing is left behind."""
import os,signal,subprocess,sys,time
B=os.path.join(os.path.dirname(os.path.abspath(__file__)),'bounded.py');P=sys.executable
def run(limit,minutes,*command):
    t=time.time();r=subprocess.run([P,'-I',B,f'--memory={limit}',f'--minutes={minutes}','--',*command],env={**os.environ,'BOUNDED_BOOKED':str(limit)},capture_output=True,text=True);return r.returncode,r.stdout,time.time()-t
alive=lambda mark:subprocess.run(['pgrep','-f',mark],capture_output=True,text=True).stdout.split()
other=subprocess.Popen([P,'-c','import time;time.sleep(60) #bounded-other'])
try:
    assert run(300,1,P,'-c','print("hi");raise SystemExit(7)')[0]==7;print('ok exit passes through')
    c,o,t=run(150,1,P,'-c','import time;x=b"1"*(300<<20);time.sleep(50) #bounded-big');assert c==125 and 'ENDED' in o and t<20 and not alive('bounded-big'),(c,o,t);print('ok above the memory')
    c,o,t=run(150,1,P,'-c','import subprocess,sys,time;subprocess.Popen([sys.executable,"-c","import time;x=b\\"1\\"*(300<<20);time.sleep(50) #bounded-away"],start_new_session=True);time.sleep(50)');assert c==125 and not alive('bounded-away'),(c,o);print('ok a detached child counts and ends')
    c,o,t=run(300,.05,'sh','-c','sleep 41 & sleep 42');assert c==124 and t<14 and not alive('^sleep 4[12]$'),(c,o,t);print('ok over the time')
    c,o,t=run(300,1,'sh','-c','sleep 43 & exit 0');assert c==0 and 'left behind' in o and not alive('^sleep 43$'),(c,o);print('ok nothing left behind')
    p=subprocess.Popen([P,'-I',B,'--memory=300','--','sleep','44'],env={**os.environ,'BOUNDED_BOOKED':'300'},stdout=subprocess.DEVNULL);time.sleep(2);p.send_signal(signal.SIGTERM);assert p.wait(15)==143 and not alive('^sleep 44$');print('ok a signal ends it')
    r=subprocess.run([P,'-I',B,'--memory=300','--','pwd'],env={**os.environ,'BOUNDED_BOOKED':'300','BOUNDED_FOLDER':'/private/tmp'},capture_output=True,text=True);assert r.stdout.startswith('/private/tmp\n');print('ok the folder of the caller')
    assert run(300,1)[0]==2 and other.poll() is None;print('ok wrong call; the stranger lives')
finally:other.kill()
