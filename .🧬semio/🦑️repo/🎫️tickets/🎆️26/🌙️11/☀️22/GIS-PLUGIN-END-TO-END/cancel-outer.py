from pathlib import Path
import fcntl, json, os, pty, shutil, signal, subprocess, sys, termios, time
root=Path.cwd()
ticket=Path(__file__).parent
fixture=ticket/"cancel-fixture.ts"
dir=ticket/"🗑️generated"/"cancel-outer"
mode=sys.argv[1]
shutil.rmtree(dir,ignore_errors=True)
dir.mkdir(parents=True)
args=["repo","tools","exec","--light","bun","--",str(fixture),"owner",str(dir)]
master=slave=None
if mode=="pty":
 master,slave=pty.openpty()
 def control():
  os.setsid()
  fcntl.ioctl(slave,termios.TIOCSCTTY,0)
 child=subprocess.Popen(args,stdin=slave,stdout=slave,stderr=slave,preexec_fn=control)
 os.close(slave)
else:
 child=subprocess.Popen(args,stdin=subprocess.DEVNULL,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,env={**os.environ,**({"CANCEL_FIXTURE_EARLY":"1"} if mode=="early" else {})})
def alive(pid):
 try: os.kill(pid,0); return True
 except ProcessLookupError: return False
pids=[]
try:
 names=("early",) if mode=="early" else ("a","b")
 deadline=time.monotonic()+15
 while time.monotonic()<deadline and not all((dir/name).exists() for name in names) and child.poll() is None: time.sleep(.025)
 if not all((dir/name).exists() for name in names): raise RuntimeError("children not ready; launcher exit="+str(child.poll()))
 if mode=="early": pids.append(int((dir/"early").read_text()))
 else:
  for name in names: pids.extend(json.loads((dir/name).read_text()))
 if mode=="pty": os.write(master,b"\x03")
 else: os.kill(child.pid,signal.SIGINT)
 deadline=time.monotonic()+15
 while time.monotonic()<deadline and (child.poll() is None or any(alive(pid) for pid in pids)): time.sleep(.025)
 live=[pid for pid in pids if alive(pid)]
 print(json.dumps({"mode":mode,"signal":"pty Ctrl-C" if mode=="pty" else "SIGINT to launcher","code":child.poll(),"live":live,"count":len(pids)}),flush=True)
 if child.poll()!=130 or live: raise RuntimeError("outer cancellation incomplete")
finally:
 if child.poll() is None: child.kill();child.wait()
 for pid in pids:
  if alive(pid):
   try: os.kill(pid,signal.SIGKILL)
   except ProcessLookupError: pass
 if master is not None: os.close(master)
 shutil.rmtree(dir,ignore_errors=True)
