"""🧪️ Laws of `bounded.py`, with small memory: the exit passes through, above the memory and over the time only its own processes end, also detached ones, a signal ends them, nothing is left behind, and no way of starting reaches the service manager: an invented `launchctl` is never run by name, path, script, cleaned environment, bun or a detached child, and the real one is refused even its harmless `version`."""
import os,shutil,signal,subprocess,sys,tempfile,time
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
    with tempfile.TemporaryDirectory() as t:
        t=os.path.realpath(t);tool,log,script=t+'/bin/launchctl',t+'/log',t+'/script.sh';os.mkdir(t+'/bin')
        for f,text in ((tool,'#!/bin/sh\necho "$*" >> '+log+'\n'),(script,'#!/bin/sh\n'+tool+' bootstrap gui/501 x.plist\n')):open(f,'w').write(text);os.chmod(f,0o755)
        os.environ.update(BOUNDED_ALSO_REFUSE=tool,PATH=t+'/bin:'+os.environ['PATH']);bun=shutil.which('bun')
        ways={'by name':['sh','-c','launchctl bootstrap gui/501 x.plist'],'a redirected home':['env','HOME='+t,'launchctl','kickstart','x'],'detached':[P,'-c','import subprocess,sys;sys.exit(subprocess.Popen(["launchctl","load","x"],start_new_session=True).wait())']}
        if sys.platform=='darwin':ways.update({'by path':[tool,'bootout','x'],'from a script':[script],'a cleaned environment':['env','-i','/bin/sh','-c',tool+' enable x'],'the real one':['/bin/launchctl','version'],**({'bun':[bun,'-e','process.exit(Bun.spawnSync(["'+tool+'","unload","x"]).exitCode)']} if bun else {})})
        for name,way in ways.items():
            c,o,_=run(600,1,*way);assert c!=0 and not os.path.exists(log),(name,c,o)
        assert run(300,1,'ps','-o','pid=','-p','1')[0]==0
        subprocess.run([tool,'control']);assert os.path.exists(log)
        os.environ['PATH']=os.environ['PATH'].split(':',1)[1];del os.environ['BOUNDED_ALSO_REFUSE'];print('ok no service manager:',', '.join(ways))
    assert run(300,1)[0]==2 and other.poll() is None;print('ok wrong call; the stranger lives')
finally:other.kill()
