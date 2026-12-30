"""🛑️ Ends slow-copy.py for a machine whose sync has left attest or activity standing in the store for five minutes (m01: three), and says so; ends itself when no copy runs. Usage: python3 -I copy-guard.py"""
import os,re,signal,subprocess,time
while True:
    rows=[l.split(None,1) for l in subprocess.run(["ps","ax","-ww","-o","pid=,command="],capture_output=True,text=True).stdout.split("\n") if "slow-copy.py" in l and "sh -c" not in l and "Python" in l]
    if not rows:
        time.sleep(20)
        if not subprocess.run(["pgrep","-f","slow-copy.py"],capture_output=True).stdout:break
        continue
    for pid,command in rows:
        m=re.search(r"slow-copy\.py\s+(m\d\d)",command)
        if not m:continue
        D=f"/Users/Shared/semio-store/v1/origins/g1-{m[1]}/";age=max(time.time()-os.path.getmtime(D+f) for f in("attest.json","activity.json"))
        if age>(180 if m[1]=='m01' else 300):os.kill(int(pid),signal.SIGTERM);print(time.strftime("%T"),m[1],f"silent for {age:.0f} s, copy ended",flush=True)
    time.sleep(15)
