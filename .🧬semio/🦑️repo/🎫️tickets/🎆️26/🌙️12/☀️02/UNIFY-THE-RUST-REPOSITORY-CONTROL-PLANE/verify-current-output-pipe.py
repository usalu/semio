"""🚰 Hold a real private catalogue worker output pipe without a reader."""
import array,fcntl,json,os,signal,subprocess,sys,termios,time
from pathlib import Path
binary,argument,root,request,action=sys.argv[1:]
with subprocess.Popen([binary,argument],cwd=root,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,bufsize=0) as child:
 try:
  child.stdin.write(Path(request).read_bytes());child.stdin.close();deadline=time.monotonic()+7;queued=0
  while time.monotonic()<deadline and child.poll() is None:
   count=array.array('i',[0]);fcntl.ioctl(child.stdout,termios.FIONREAD,count,True);queued=count[0]
   if queued>=4096:break
   time.sleep(.02)
  if child.poll() is not None or queued<4096:raise RuntimeError('No blocked output: '+repr((child.poll(),queued,child.stderr.read() if child.poll() is not None else b'')))
  time.sleep(.2)
  if action=='interrupt':
   start=time.monotonic();child.send_signal(signal.SIGINT)
   try:status=child.wait(timeout=1);ok=status==130
   except subprocess.TimeoutExpired:status='timeout';ok=False
   print(json.dumps({'id':'current-catalogue-blocked-output-interrupt','queuedBytes':queued,'status':status,'elapsedSeconds':round(time.monotonic()-start,3),'passed':ok}),flush=True)
  else:
   data=child.stdout.read();status=child.wait(timeout=10);document=json.loads(json.loads(data)['current']['catalogue']['document']);first='wide000000'+'x'*40;last='wide002499'+'x'*40
   ok=status==0 and first in document and last in document
   print(json.dumps({'id':'current-catalogue-resumed-drain','queuedBytes':queued,'status':status,'bytes':len(data),'passed':ok}),flush=True)
  sys.exit(0 if ok else 1)
 finally:
  if child.poll() is None:child.kill()
  child.wait()
