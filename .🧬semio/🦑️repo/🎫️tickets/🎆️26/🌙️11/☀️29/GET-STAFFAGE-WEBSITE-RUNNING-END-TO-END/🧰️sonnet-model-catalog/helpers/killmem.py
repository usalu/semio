import subprocess,os,signal
me=os.getpid()
for l in subprocess.run(["ps","-axo","pid=,command="],capture_output=True,text=True).stdout.splitlines():
    pid,_,cmd=l.strip().partition(" ")
    if int(pid)!=me and "unit-mem.ts" in cmd and "guard.py" not in cmd and "ps -axo" not in cmd:
        try: os.kill(int(pid),signal.SIGTERM); print("kill",pid)
        except Exception as e: print(e)
