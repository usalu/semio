import subprocess,os,signal
me=os.getpid()
for l in subprocess.run(["ps","-axo","pid=,command="],capture_output=True,text=True).stdout.splitlines():
    pid,_,cmd=l.strip().partition(" ")
    if int(pid)!=me and any(k in cmd for k in ("sonnet-model-catalog/direct.ts","sonnet-model-catalog/clip-facts.ts","sonnet-model-catalog/fbx-mem.ts","sonnet-model-catalog/unit-mem.ts","sonnet-model-catalog/facts.sh")) and "ps -axo" not in cmd:
        try: os.kill(int(pid),signal.SIGTERM)
        except Exception: pass
