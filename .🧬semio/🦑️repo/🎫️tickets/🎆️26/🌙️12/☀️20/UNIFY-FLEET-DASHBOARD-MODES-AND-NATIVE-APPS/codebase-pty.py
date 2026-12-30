from pathlib import Path
import pty,os,select,time,subprocess
app=Path(__file__).parent/'🗑️generated/target/debug/semio'
m,s=pty.openpty()
p=subprocess.Popen([app,'tui'],stdin=s,stdout=s,stderr=s,env={**os.environ,'SEMIO_LANGUAGE':'en','SEMIO_DASHBOARD_TERMINAL':'plain'})
try:
 for key,needle in [('codebase','Needs rebuild'),('dag','estimateMs │ etaMs'),('health','blocked │ broken'),('critical','Critical path'),('timings','otherDurationMs'),('cache','remoteHits'),('artifacts','scope │ kind'),('tickets','startedAt │ id'),('goals','due │ id'),('issues','severity │ title'),('builds','target │ kind')]:
  os.write(m,(key+'\n').encode())
  end=time.monotonic()+42
  data=b''
  while needle.encode() not in data and time.monotonic()<end:
   if select.select([m],[],[],1)[0]:data+=os.read(m,65536)
  assert needle.encode() in data,key
 os.write(m,b'q\n')
 assert p.wait(timeout=5)==0
 print('Terminal views passed')
finally:
 if p.poll()==None:p.terminate()
 os.close(m);os.close(s)
