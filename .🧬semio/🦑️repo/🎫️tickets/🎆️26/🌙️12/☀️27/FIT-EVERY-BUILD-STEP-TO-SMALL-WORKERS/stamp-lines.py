"""⏱️ Runs a command and writes its output with the seconds since the start before every line; ends with its elapsed and exit code. usage: stamp-lines.py <log> <limit seconds> <command...>"""
import os,signal,subprocess,sys,time
log,limit,cmd=open(sys.argv[1],'w',buffering=1),int(sys.argv[2]),sys.argv[3:];t=time.monotonic()
log.write(time.strftime('start %T load ')+str(os.getloadavg())+'\n');p=subprocess.Popen(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors='replace')
def ring(*_):log.write(f'{time.monotonic()-t:8.1f} LIMIT, SIGINT to {p.pid}\n');p.send_signal(signal.SIGINT)
signal.signal(signal.SIGALRM,ring);signal.alarm(limit)
for line in p.stdout:log.write(f'{time.monotonic()-t:8.1f} {line}')
c=p.wait();log.write(f'{time.monotonic()-t:8.1f} END exit {c} '+time.strftime('%T')+' load '+str(os.getloadavg())+'\n');print('exit',c,'after',round(time.monotonic()-t),'s');sys.exit(0)
