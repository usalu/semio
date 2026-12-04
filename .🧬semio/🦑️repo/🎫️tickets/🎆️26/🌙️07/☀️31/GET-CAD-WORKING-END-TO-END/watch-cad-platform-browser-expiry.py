"""⏳ Resume the unsubmitted platform browser waiter only after its exact prior expiry."""
import argparse,importlib.util,os,re,signal,subprocess,sys,time
from pathlib import Path
from watch_priority_owners import alive,positive_pid
sys.dont_write_bytecode=True
TICKET=Path(__file__).resolve().parent;ROOT=TICKET.parents[6];OUT=TICKET/"🗑️generated"
TERMINAL="Readiness/preflight wait ended; no browser submitted"
LOGS=(OUT/"cad-platform-linux-x64-fleet-browser.log",OUT/"cad-platform-win32-x64-fleet-browser.log")

spec=importlib.util.spec_from_file_location("browser_waiter",TICKET/"run-cad-browser-platform-when-ready.py")
browser=importlib.util.module_from_spec(spec);spec.loader.exec_module(browser)

def resume_eligible(retired,logs):
 if not retired or len(logs)!=2:return False
 try:browser.resume_selection(dict(zip(browser.WORKERS,logs)));return True
 except ValueError:return False

def terminate(_signum,_frame):raise KeyboardInterrupt

def main():
 parser=argparse.ArgumentParser(description=__doc__);parser.add_argument("--owner-pid",type=positive_pid,required=True);parser.add_argument("--wrapper-pid",type=positive_pid,required=True);parser.add_argument("--origins",type=Path,required=True);parser.add_argument("--label");parser.add_argument("--wait",type=int,default=43200);args=parser.parse_args()
 if args.owner_pid==args.wrapper_pid or not args.origins.is_dir() or args.wait<=0 or (args.label is not None and not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*",args.label)):parser.error("distinct prior PIDs, existing origins, positive wait and valid label required")
 suffix="" if args.label is None else "-"+args.label
 path=OUT/f"cad-platform-browser-after-expiry{suffix}.log";claim=OUT/f"cad-platform-browser-expiry-resume{suffix}.claim"
 with path.open("x",encoding="utf-8",buffering=1) as log:
  def say(line):print(line,file=log,flush=True)
  say(f"Expiry watcher PID {os.getpid()}; awaiting owner {args.owner_pid} and wrapper {args.wrapper_pid}")
  deadline=time.monotonic()+7200
  while time.monotonic()<deadline and (alive(args.owner_pid) or alive(args.wrapper_pid)):time.sleep(10)
  retired=not alive(args.owner_pid) and not alive(args.wrapper_pid)
  try:logs=[path.read_text(encoding="utf-8") for path in LOGS]
  except OSError as error:say("SKIPPED: browser logs unavailable: "+str(error));return 2
  if not resume_eligible(retired,logs):say("SKIPPED: exact unsubmitted expiry and prior-owner retirement not established");return 2
  with claim.open("x",encoding="utf-8") as evidence:print(f"owner={args.owner_pid} wrapper={args.wrapper_pid}",file=evidence,flush=True)
  if alive(args.owner_pid) or alive(args.wrapper_pid) or not resume_eligible(True,[path.read_text(encoding="utf-8") for path in LOGS]):say("SKIPPED: prior owner or browser evidence changed after claim");return 2
  command=["repo","tools","exec","--light","python","--",str(TICKET/"run-cad-browser-platform-when-ready.py"),"--origins",str(args.origins),"--wait",str(args.wait),"--resume-unsubmitted"]
  say("Starting exactly one unsubmitted browser waiter after verified expiry")
  group={"creationflags":subprocess.CREATE_NEW_PROCESS_GROUP} if os.name=="nt" else {"start_new_session":True}
  child=subprocess.Popen(command,cwd=ROOT,stdout=log,stderr=subprocess.STDOUT,**group)
  try:code=child.wait();say(f"Resumed browser waiter exit {code}");return code
  finally:
   if child.poll() is None:
    try:
     if os.name=="nt":child.send_signal(signal.CTRL_BREAK_EVENT)
     else:os.killpg(child.pid,signal.SIGTERM)
     child.wait(timeout=30)
    except subprocess.TimeoutExpired:
     if os.name=="nt":child.kill()
     else:os.killpg(child.pid,signal.SIGKILL)
     child.wait()
    except ProcessLookupError:child.wait()
if __name__=="__main__":
 signal.signal(signal.SIGTERM,terminate)
 try:raise SystemExit(main())
 except KeyboardInterrupt:raise SystemExit(130)
