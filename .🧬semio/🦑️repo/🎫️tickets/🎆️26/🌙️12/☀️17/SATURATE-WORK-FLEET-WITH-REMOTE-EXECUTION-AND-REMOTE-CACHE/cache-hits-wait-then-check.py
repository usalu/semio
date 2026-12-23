"""⏳️ Waits until memory pressure has been `normal` for two minutes, 32 GiB are free and no other `repo land check` runs, then starts the guarded check of one stage."""
import os,shutil,subprocess,sys,time
stage,log=sys.argv[1],sys.argv[2]; calm=0; began=time.time()
while calm<12:
    time.sleep(10)
    level=subprocess.run(["sysctl","-n","kern.memorystatus_vm_pressure_level"],capture_output=True,text=True).stdout.strip()
    busy=subprocess.run(["pgrep","-f","^[^ ]*repo land check "],capture_output=True).returncode==0
    calm=calm+1 if level=="1" and not busy and shutil.disk_usage("/private/tmp").free>32*2**30 else 0
    if time.time()-began>3*3600: print("GAVE UP after 3 h: pressure",level,"other check running",busy);sys.exit(75)
print("starting",time.strftime("%H:%M:%S"),flush=True)
os.execv(sys.executable,[sys.executable,"-I",os.path.join(os.path.dirname(os.path.abspath(__file__)),"cache-hits-hub-check.py"),stage,log])
