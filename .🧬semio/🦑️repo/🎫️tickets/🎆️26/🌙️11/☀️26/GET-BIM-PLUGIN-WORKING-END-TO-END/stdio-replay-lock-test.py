import os, subprocess, sys, tempfile
from pathlib import Path
from stdio_replay_lock import acquire
root=Path(__file__).resolve().parent
with tempfile.TemporaryDirectory(dir=root/"🗑️generated") as directory:
 path=Path(directory)/"owner.lock"
 code="from stdio_replay_lock import acquire; import sys,time; f=acquire(sys.argv[1], {'pid':__import__('os').getpid()}); print('held',flush=True); time.sleep(60)"
 child=subprocess.Popen([sys.executable,"-c",code,str(path)],cwd=root,stdout=subprocess.PIPE,text=True)
 try:
  assert child.stdout.readline().strip()=="held"
  try: acquire(path,{"pid":os.getpid()})
  except BlockingIOError: pass
  else: raise AssertionError("live holder not excluded")
 finally:
  child.kill(); child.wait()
 with acquire(path,{"pid":os.getpid()}) as owned:
  assert owned and path.exists()
 print("live exclusion and dead-holder recovery passed")
