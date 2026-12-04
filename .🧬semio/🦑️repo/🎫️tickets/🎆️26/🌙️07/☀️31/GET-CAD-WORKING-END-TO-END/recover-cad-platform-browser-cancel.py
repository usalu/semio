"""🛟 Resume exactly the cancelled, unsubmitted CAD platform waiter once."""
import hashlib,importlib.util,json,os,signal,subprocess,sys
from pathlib import Path
from watch_priority_owners import process_state
sys.dont_write_bytecode=True
TICKET=Path(__file__).resolve().parent;OUT=TICKET/"🗑️generated"
OWNERS=(75746,75730,88354,38859,38849,95106,95074)
CANCEL="Process 75746 received SIGTERM from owned execution python (killing process 75730): cancelled Victim created at 1796304775000, sender created at 1796304774000 (ms since the epoch)."
STOP="Internal error: python stopped: cancelled. (reference 4d009193)"
WAIT=("Waiting for g1-m04 native readiness and successful existing preflight; no browser submitted","Waiting for g1-m05 native readiness and successful existing preflight; no browser submitted")
LOGS=(OUT/"cad-platform-linux-x64-fleet-browser.log",OUT/"cad-platform-win32-x64-fleet-browser.log")
EVIDENCE=OUT/"cad-platform-browser-after-expiry.log";CLAIM=OUT/"cad-platform-browser-cancel-resume.claim"

def eligible(retired,evidence,logs):
 return bool(retired and len(logs)==2 and evidence.count(CANCEL)==1 and evidence.count(STOP)==1 and all(text.splitlines() and text.splitlines()[-1]==wait and "Submitting signed browser test: " not in text and "Fleet browser operation exited " not in text for text,wait in zip(logs,WAIT)))

def owners_retired():return all(process_state(pid)=="absent" for pid in OWNERS)

def no_duplicate():
 if os.name=="nt":return False
 try:
  result=subprocess.run(["ps","-axo","pid=,command="],capture_output=True,text=True,check=True,timeout=10)
  return not any(any(name in line for name in ("run-cad-browser-platform-when-ready.py","watch-cad-platform-browser-expiry.py")) for line in result.stdout.splitlines())
 except (OSError,subprocess.SubprocessError):return False

def main():
 origins=Path("/Volumes/semio-store/v1/origins")
 if not origins.is_dir() or not owners_retired() or not no_duplicate():raise SystemExit("SKIPPED: ownership or origins unavailable")
 evidence=EVIDENCE.read_text(encoding="utf-8");logs=[p.read_text(encoding="utf-8") for p in LOGS]
 if not eligible(True,evidence,logs):raise SystemExit("SKIPPED: exact cancelled unsubmitted evidence absent")
 digests=[hashlib.sha256(s.encode()).hexdigest() for s in [evidence,*logs]]
 with CLAIM.open("x",encoding="utf-8") as claim:json.dump({"owners":OWNERS,"sha256":digests},claim);claim.flush();os.fsync(claim.fileno())
 if not owners_retired() or not no_duplicate() or [hashlib.sha256(p.read_bytes()).hexdigest() for p in [EVIDENCE,*LOGS]]!=digests:raise SystemExit("SKIPPED: evidence or ownership changed after claim")
 spec=importlib.util.spec_from_file_location("browser",TICKET/"run-cad-browser-platform-when-ready.py");browser=importlib.util.module_from_spec(spec);spec.loader.exec_module(browser)
 def resume(current):
  if list(current.values())!=logs or not owners_retired() or not no_duplicate() or EVIDENCE.read_text(encoding="utf-8")!=evidence:raise ValueError("Cancellation evidence changed before browser admission")
  return set(browser.WORKERS),{}
 sys.argv=[str(TICKET/"run-cad-browser-platform-when-ready.py"),"--origins",str(origins),"--wait","43200","--resume-unsubmitted"]
 print("Starting exactly one cancelled, unsubmitted browser waiter under the existing platform gate",flush=True)
 signal.signal(signal.SIGTERM,browser.terminate)
 try:return browser.main(resume)
 except KeyboardInterrupt:return 130
if __name__=="__main__":raise SystemExit(main())
