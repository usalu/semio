import subprocess,os,signal
me=os.getpid()
out=subprocess.run(["ps","-axo","pid=,command="],capture_output=True,text=True).stdout.splitlines()
for l in out:
    pid,_,cmd=l.strip().partition(" ")
    pid=int(pid)
    if pid==me: continue
    if ("sonnet-model-catalog/lanes.py" in cmd and cmd.startswith("python3")) or ("sonnet-model-catalog/direct.ts" in cmd and "ps -axo" not in cmd):
        print("kill",pid,cmd[:60]); 
        try: os.kill(pid,signal.SIGTERM)
        except Exception as e: print(e)
