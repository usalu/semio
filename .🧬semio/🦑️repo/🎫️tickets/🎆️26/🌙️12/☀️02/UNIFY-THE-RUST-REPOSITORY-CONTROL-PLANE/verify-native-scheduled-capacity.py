"""🗓️ Observe the scheduler journal, kernel ledger and physical child through the public command."""
import json,os,subprocess,sys,tempfile,time
from pathlib import Path

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
def until(read,seconds=25):
 end=time.monotonic()+seconds
 while time.monotonic()<end:
  value=read()
  if value:return value
  time.sleep(.02)
 raise TimeoutError("public scheduler observation did not arrive")

if sys.argv[1]=="child":
 scope=Path(os.environ["SEMIO_SCHEDULE_TEST_SCOPE"])
 with (scope/"launches").open("a") as out: print(os.getpid(),os.environ["SEMIO_SCHEDULED_JOB"],os.environ["SEMIO_HOST_CAPACITY_GRANT"],file=out)
 until(lambda:(scope/"release").exists(),45)
 print("literal child output")
 sys.exit(7)

cli,initializer=[str(Path(x).resolve()) for x in sys.argv[1:]]
root=Path.cwd()
for language in ["en","de"]:
 with tempfile.TemporaryDirectory(dir=generated,prefix="scheduling-") as location:
  scope=Path(location);cwd=scope/"workspace";cwd.mkdir();scheduler=scope/"scheduler";gate=scope/"capacity"
  subprocess.run([initializer,"--init",str(gate)],check=True)
  env={key:value for key,value in os.environ.items() if not key.startswith("SEMIO_HOST_CAPACITY_") and key not in ["SEMIO_SCHEDULED_JOB","SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID"]}
  env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scheduler),SEMIO_SCHEDULE_TEST_SCOPE=str(scope),SEMIO_REPO_PROFILE="1",SEMIO_LANGUAGE=language)
  argv=[cli,"--repo",str(root),"--lang="+language,"capacity","run","--memory=64","--cpu=1","--",cli,"--repo",str(root),"tools","exec","--light","python","--",str(Path(__file__).resolve()),"child"]
  def events():
   p=scheduler/"log.ndjson"
   return [json.loads(line)["e"] for line in p.read_bytes().splitlines() if line.endswith(b"}")] if p.exists() else []
  processes=[]
  try:
   def start():
    proc=subprocess.Popen(argv,cwd=cwd,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    processes.append(proc);return proc
   runner=start()
   until(lambda:(scope/"launches").exists())
   watcher=start()
   until(lambda:any(e["type"]=="attached" for e in events()))
   assert len(list((gate/"grants").glob("*.json")))==1
   (scope/"release").touch()
   a,ae=runner.communicate(timeout=35);b,be=watcher.communicate(timeout=35)
   assert runner.returncode==7 and watcher.returncode==1 and a.strip()=="literal child output" and not b,(runner.returncode,watcher.returncode,a,b,ae[-1200:],be[-1200:])
   rows=events()
   assert (scope/"launches").read_text().count("\n")==1
   assert sum(e["type"]=="submitted" for e in rows)==1 and sum(e["type"]=="completed" for e in rows)==1
   assert not list((gate/"grants").glob("*.json")) and not list((gate/"queue").glob("*.json"))
   assert "capacity.native.scheduler" in ae and "capacity.native.scheduler" in be,(ae[-2200:],be[-1000:])
   if os.environ.get("SEMIO_TEST_DIRECT_SCHEDULING")=="1":
    for proc,log in [(runner,ae),(watcher,be)]:
     header=f"#repo-profile\tversion=1\tpid={proc.pid}\tunit=ms"
     own=[section.split("#total",1)[0] for section in log.split(header)[1:]]
     assert own and any("capacity.native.supervisor" in section for section in own) and all("door.runtime" not in section for section in own),(proc.pid,own)
   print(language,runner.returncode,watcher.returncode,len(rows),flush=True)
  finally:
   (scope/"release").touch()
   for proc in processes:
    if proc.poll() is None:proc.terminate()
    proc.wait(timeout=10)
